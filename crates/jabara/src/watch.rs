//! ファイル監視（notify）。
//!
//! エディタの連続保存を debounce でまとめ、変更があればコールバックを呼ぶ。
//!
//! ⚠️ **出力ディレクトリを必ず除外すること**。`dist/` の変更を拾うと
//! 再ビルド → 変更検知 → 再ビルドの無限ループになる。コンテンツインクルード
//! （`file=` 参照）のためにプロジェクトルート全体を監視する運用になったため、
//! 除外は [`WatchIgnore`] で明示的に渡す（隠しディレクトリ配下は
//! `.git` / `.setoka` を含めて常に無視する）。
//!
//! ⚠️ **イベントの種類で絞ること**。Linux（inotify）の notify はファイルを
//! 開いた・読んだだけのイベントも届けるため、種類を見ずに「変更」とすると
//! ビルドが原稿を読むたびに再ビルドが起き、止まらなくなる（macOS の FSEvents は
//! 開いただけでは通知しないので気付きにくい）。種類を捨てる debouncer を使わず、
//! 受信・絞り込み・debounce をこのモジュールの監視スレッドで行う。
//!
//! コールバックの panic は監視スレッドで受け止め、[`WatchFailure`] で
//! 呼び出し側へ知らせる。監視スレッドの panic は main の `catch_unwind` に
//! 届かないため、知らせないと監視だけが黙って止まり配信が残る。

use std::any::Any;
use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Component, Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use notify::event::{AccessKind, AccessMode};
use notify::{Event, EventKind, RecursiveMode, Watcher};
use tokio::sync::oneshot;

use crate::error::ServerError;

/// 監視ハンドル。drop すると監視が止まるため、watch 中は保持し続けること
pub struct WatchHandle {
    _watcher: notify::RecommendedWatcher,
    failure: Option<WatchFailure>,
}

impl WatchHandle {
    /// 監視スレッドが panic で止まったときに知らせる合図を取り出す
    /// （2 回目以降は None）。[`crate::ServeOptions::watch_failure`] に渡すと、
    /// 監視が止まった時点で配信も止めて `serve` が Err を返す
    pub fn take_failure(&mut self) -> Option<WatchFailure> {
        self.failure.take()
    }
}

/// 監視スレッドがコールバックの panic で止まったことの合図。
/// 中身は panic のメッセージ
pub struct WatchFailure {
    rx: oneshot::Receiver<String>,
}

impl WatchFailure {
    /// 監視が panic で止まるまで待ち、メッセージを返す。監視が正常に終わった
    /// （ハンドルの drop 等で送り手が消えた）ときは完了しない
    pub(crate) async fn wait(self) -> String {
        match self.rx.await {
            Ok(message) => message,
            Err(_) => std::future::pending().await,
        }
    }
}

/// 1 回の debounce で待つ上限（debounce 間隔の倍数）。変更が途切れず届き
/// 続けても、この時間でいったん区切ってコールバックを呼ぶ
const MAX_BATCH_FACTOR: u32 = 10;

/// 監視除外の規則。
///
/// ディレクトリ前置（出力ディレクトリ等）と隠しディレクトリは server 内の固定規則。
/// glob（`build.watch_ignore`）のような追加規則は述語で受け取る — glob の解釈は
/// setoka-core にあり、依存方向 `cli → server` を守って server は setoka-core を
/// 知らないため。
///
/// なお除外は**イベントのフィルタ**であって監視の登録自体は減らない
/// （notify にパス単位の除外が無い）。再ビルドの暴発は防げるが、
/// OS の監視資源は `target/` 配下にも使われる
#[derive(Default)]
pub struct WatchIgnore {
    dirs: Vec<PathBuf>,
    extra: Option<ExtraRule>,
    /// 監視ルート（[`watch`] が設定する。登録した形 = 変更パスの形）。隠しディレクトリの
    /// 判定はここからの相対パスで行う
    roots: Vec<PathBuf>,
    /// `roots` を OS が解決したパス（同じ順。[`watch`] が設定する）
    real_roots: Vec<PathBuf>,
    /// [`watch`] が照合の形をそろえたか（そろえたら、変更パスと除外先を照合のたびに解決して比べる）
    prepared: bool,
}

/// 追加の除外述語（true なら除外）
type ExtraRule = Box<dyn Fn(&Path) -> bool + Send>;

impl WatchIgnore {
    /// `dirs` 配下（絶対パス。出力ディレクトリ等）を除外する
    pub fn new(dirs: Vec<PathBuf>) -> Self {
        Self {
            dirs,
            ..Self::default()
        }
    }

    /// 追加の除外述語（true なら除外）。呼び出し側の glob 判定を挿す口
    pub fn with_extra(mut self, extra: impl Fn(&Path) -> bool + Send + 'static) -> Self {
        self.extra = Some(Box::new(extra));
        self
    }

    /// 監視対象外のパスか。`dirs` 配下・構成要素に隠しディレクトリ
    /// （`.` 始まり）を含むパス・追加述語に当たるパスを無視する。
    ///
    /// 隠しディレクトリは**監視ルートからの相対パス**で判定する。イベントは絶対パスで
    /// 届くので、全構成要素を見るとルートの祖先（`~/.config/notes/` や
    /// `.claude/worktrees/…`）に `.` 始まりがあるだけで全イベントを捨て、
    /// 再ビルドが黙って止まる。ルート外のパスは全構成要素で判定する
    pub fn is_ignored(&self, path: &Path) -> bool {
        // [`watch`] が準備したときは、変更パスそのものを OS に解決させ（[`resolve`]。`..` と途中の
        // シンボリックリンクを解く）、解決した除外先と比べる。書いた形の前方一致は使わない:
        // - `/site/dist/../content/a.md` は文字列の上では `/site/dist` の下でも、実際は外（5 回目の指摘）
        // - 除外先そのものがリンク（`/project/dist` → `/external/output`）でも、イベントは
        //   `/project/dist/…` の形で届くので、解決しないと当たらない（6 回目の指摘）
        // 準備していないとき（`is_ignored` を直接呼ぶとき）は、書いた形どうしで比べる
        let excluded = if self.prepared {
            let real = resolve(path);
            // 除外先も照合のたびに今の状態で解決する。監視中に除外先がリンクとして作られたり
            // （7 回目の指摘）、リンクが付け替えられたり（前のリンク先は除外しない。8 回目の指摘）
            // するので、監視を始めたときに解決した形は使わない。setoka が渡す除外先は 2 つなので、
            // 照合ごとに解決し直しても軽い
            self.dirs.iter().any(|dir| real.starts_with(resolve(dir)))
        } else {
            self.dirs.iter().any(|dir| path.starts_with(dir))
        };
        if excluded {
            return true;
        }
        let rel = self.relative_to_root(path).unwrap_or(path);
        if rel.components().any(|c| {
            c.as_os_str()
                .to_str()
                .is_some_and(|name| name.starts_with('.') && name.len() > 1)
        }) {
            return true;
        }
        self.extra.as_ref().is_some_and(|f| f(path))
    }

    /// 変更パスの、それを含む監視ルートのうちいちばん深いもの（相対パスがいちばん短くなるもの）からの
    /// 相対パス（隠しディレクトリの判定に使う。登録の順に依らない）。イベントのパスが登録した形でも
    /// 解決した形でも当たるよう、両方のルートの形で探す。どのルートの下でもなければ `None`
    fn relative_to_root<'a>(&self, path: &'a Path) -> Option<&'a Path> {
        self.roots
            .iter()
            .chain(&self.real_roots)
            .filter_map(|root| path.strip_prefix(root).ok())
            .min_by_key(|rel| rel.components().count())
    }

    /// 監視ルートを受け取り、照合に使う形（絶対パスのルートと除外先・OS が解決したルート）をそろえる。
    /// [`watch`] が登録の前に呼ぶ。返すのは登録する形の監視ルート
    fn prepare(&mut self, paths: &[PathBuf]) -> std::io::Result<Vec<PathBuf>> {
        let paths = paths
            .iter()
            .map(std::path::absolute)
            .collect::<Result<Vec<_>, _>>()?;
        self.dirs = self
            .dirs
            .iter()
            .map(std::path::absolute)
            .collect::<Result<Vec<_>, _>>()?;
        // 監視ルートは既にある（無ければ登録が notify のエラーにする。ここでは書いた形のまま
        // 持って、エラーを notify に任せる）
        self.real_roots = paths
            .iter()
            .map(|path| path.canonicalize().unwrap_or_else(|_| path.clone()))
            .collect();
        self.roots = paths.clone();
        self.prepared = true;
        Ok(paths)
    }
}

/// `paths` を再帰監視し、変更が落ち着いたら `on_change` を呼ぶ。
/// `ignore` に当たる変更と、内容を変えない種類のイベント（開いた・読んだだけ）では
/// 呼ばない。コールバックは監視スレッド上で実行され、除外を除いた変更パス
/// （重複除去・ソート済み）を受け取る。
///
/// コールバックが panic したら監視を止め、[`WatchHandle::take_failure`] の合図へ
/// メッセージを送る。
///
/// 相対パスの `paths` はカレントディレクトリから絶対パスにして登録し（`..` は解かない = OS が
/// 解決するディレクトリを監視する）、コールバックが受け取る変更パスもその形の絶対パスになる
/// （notify 8 と同じ）。除外先（`ignore` の `dirs`）との照合は、変更パスと除外先をそれぞれ OS が
/// 解決したパス（既にある部分までを `canonicalize` し、まだ無い部分を字句的につなぐ）どうしで行う。
/// notify 9 はイベントのパスを登録した形のまま返すので、書いた形どうしで比べると、相対のルート・
/// `..` やシンボリックリンクを経由したルート・入れ子のルート・リンクの除外先で、除外先（出力
/// ディレクトリ）の変更を除けなかったり、除外先の外の原稿まで除いたりする（PR #131 のレビュー指摘 6 回）。
/// 除外先は照合のたびに今の状態で解決する（監視中にリンクとして作られる・付け替えられることがある。
/// 7・8 回目の指摘）
pub fn watch(
    paths: &[PathBuf],
    mut ignore: WatchIgnore,
    debounce: Duration,
    on_change: impl FnMut(&[PathBuf]) + Send + 'static,
) -> Result<WatchHandle, ServerError> {
    let paths = ignore.prepare(paths)?;
    for dir in &ignore.dirs {
        tracing::debug!("監視除外: {}", dir.display());
    }
    let (event_tx, event_rx) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(event_tx)?;
    for path in &paths {
        watcher.watch(path, RecursiveMode::Recursive)?;
        tracing::info!("監視中: {}", path.display());
    }

    let (failure_tx, failure_rx) = oneshot::channel();
    std::thread::Builder::new()
        .name("setoka-watch".to_string())
        .spawn(move || run_loop(&event_rx, &ignore, debounce, on_change, failure_tx))?;

    Ok(WatchHandle {
        _watcher: watcher,
        failure: Some(WatchFailure { rx: failure_rx }),
    })
}

/// 絶対パスを OS が解決したパスにする。まだ無いパス（作られる前の出力ディレクトリ）は、既にある
/// いちばん深い祖先までを解決（`canonicalize` = `..` とシンボリックリンクを OS の規則で解く）し、
/// 残りの構成要素を字句的につなぐ（無い部分に `..` があれば 1 つ戻る）
fn resolve(path: &Path) -> PathBuf {
    let components: Vec<Component> = path.components().collect();
    for depth in (1..=components.len()).rev() {
        let prefix: PathBuf = components[..depth].iter().collect();
        let Ok(mut out) = prefix.canonicalize() else {
            continue;
        };
        for component in &components[depth..] {
            match component {
                Component::CurDir => {}
                Component::ParentDir => {
                    out.pop();
                }
                other => out.push(other.as_os_str()),
            }
        }
        return out;
    }
    // ルートさえ解決できない（ありえないが）ときは書いた形のまま
    path.to_path_buf()
}

/// 監視スレッドの本体。最初のイベントを待ち、静かになるまで（`debounce` の間
/// 次が来なくなるまで）集めてからコールバックを呼ぶ。送り手（watcher）が
/// drop されたら抜ける
fn run_loop(
    events: &mpsc::Receiver<notify::Result<Event>>,
    ignore: &WatchIgnore,
    debounce: Duration,
    mut on_change: impl FnMut(&[PathBuf]),
    failure: oneshot::Sender<String>,
) {
    let max_batch = debounce * MAX_BATCH_FACTOR;
    loop {
        let Ok(first) = events.recv() else {
            return;
        };
        // BTreeSet = 決定的順序と、同一パスの連続保存の重複除去
        let mut changed = BTreeSet::new();
        collect(first, ignore, &mut changed);
        let started = Instant::now();
        let mut disconnected = false;
        while started.elapsed() < max_batch {
            match events.recv_timeout(debounce) {
                Ok(event) => collect(event, ignore, &mut changed),
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => {
                    disconnected = true;
                    break;
                }
            }
        }
        if !changed.is_empty() {
            let changed: Vec<PathBuf> = changed.into_iter().collect();
            if let Err(payload) = catch_unwind(AssertUnwindSafe(|| on_change(&changed))) {
                let message = panic_message(payload.as_ref()).to_string();
                tracing::error!(
                    "監視中の再ビルドで内部エラーが起きたため、監視を止めます: {message}"
                );
                // 受け手が既に無い（配信していない）ならそのまま終わる
                let _ = failure.send(message);
                return;
            }
        }
        if disconnected {
            return;
        }
    }
}

/// イベント 1 件から、対象になる変更パスを `changed` へ足す
fn collect(event: notify::Result<Event>, ignore: &WatchIgnore, changed: &mut BTreeSet<PathBuf>) {
    match event {
        Ok(event) if is_content_change(&event.kind) => {
            changed.extend(event.paths.into_iter().filter(|p| !ignore.is_ignored(p)));
        }
        Ok(_) => {}
        Err(e) => tracing::warn!("ファイル監視エラー: {e}"),
    }
}

/// 内容が変わりうるイベントか。アクセス系（開いた・読んだ・読み取りで閉じた）は
/// 内容を変えないので捨てる。ただし書き込みを終えて閉じた（inotify の
/// `CLOSE_WRITE`）は保存の完了なので残す
fn is_content_change(kind: &EventKind) -> bool {
    match kind {
        EventKind::Access(AccessKind::Close(AccessMode::Write)) => true,
        EventKind::Access(_) => false,
        _ => true,
    }
}

/// panic のペイロードからメッセージを取り出す（`panic!` の引数は `&str` か `String`）
fn panic_message(payload: &(dyn Any + Send)) -> &str {
    if let Some(s) = payload.downcast_ref::<&str>() {
        s
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s
    } else {
        "（メッセージなし）"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 出力ディレクトリ配下は無視する() {
        let ignore = WatchIgnore::new(vec![PathBuf::from("/proj/dist")]);
        assert!(ignore.is_ignored(Path::new("/proj/dist/index.html")));
        assert!(ignore.is_ignored(Path::new("/proj/dist")));
        assert!(!ignore.is_ignored(Path::new("/proj/content/a.md")));
        assert!(!ignore.is_ignored(Path::new("/proj/src/lib.rs")));
    }

    #[test]
    fn 隠しディレクトリ配下は常に無視する() {
        let ignore = WatchIgnore::default();
        assert!(ignore.is_ignored(Path::new("/proj/.git/index")));
        assert!(ignore.is_ignored(Path::new("/proj/.setoka/cache/x.json")));
        // ファイル名が . 始まりでも無視（エディタの一時ファイル等）
        assert!(ignore.is_ignored(Path::new("/proj/content/.swp")));
        // カレント表記（"."）は無視対象にしない
        assert!(!ignore.is_ignored(Path::new("content/a.md")));
    }

    #[test]
    fn 監視ルートの祖先にある隠しディレクトリでは無視しない() {
        // ルートが `~/.config/notes` のような隠しディレクトリ配下にあっても、
        // ルートより下に `.` 始まりが無ければ変更として扱う
        let ignore = WatchIgnore {
            roots: vec![PathBuf::from("/home/u/.config/notes")],
            ..WatchIgnore::default()
        };
        assert!(!ignore.is_ignored(Path::new("/home/u/.config/notes/content/a.md")));
        // ルートより下の隠しディレクトリ・隠しファイルは従来どおり無視する
        assert!(ignore.is_ignored(Path::new("/home/u/.config/notes/.git/index")));
        assert!(ignore.is_ignored(Path::new("/home/u/.config/notes/content/.swp")));
        // ルート外（シンボリックリンク先など）は全構成要素で判定する
        assert!(ignore.is_ignored(Path::new("/other/.cache/x.md")));
    }

    #[test]
    fn 開いた_読んだだけのイベントは変更として扱わない() {
        use notify::event::{CreateKind, DataChange, ModifyKind, RemoveKind};
        // Linux の inotify は open / close(read) も届ける。これを変更とすると
        // ビルドが原稿を読むたびに再ビルドが起きて止まらない
        assert!(!is_content_change(&EventKind::Access(AccessKind::Open(
            AccessMode::Any
        ))));
        assert!(!is_content_change(&EventKind::Access(AccessKind::Close(
            AccessMode::Read
        ))));
        assert!(!is_content_change(&EventKind::Access(AccessKind::Read)));
        // 書き込みを終えて閉じた（CLOSE_WRITE）は保存の完了なので残す
        assert!(is_content_change(&EventKind::Access(AccessKind::Close(
            AccessMode::Write
        ))));
        assert!(is_content_change(&EventKind::Modify(ModifyKind::Data(
            DataChange::Any
        ))));
        assert!(is_content_change(&EventKind::Create(CreateKind::File)));
        assert!(is_content_change(&EventKind::Remove(RemoveKind::File)));
        assert!(is_content_change(&EventKind::Any));
    }

    /// テスト用の監視ループ。イベントの送り口と、コールバックが受け取った
    /// 変更パスの受け口、panic の合図を返す
    fn spawn_loop(
        panic_on_call: bool,
    ) -> (
        mpsc::Sender<notify::Result<Event>>,
        mpsc::Receiver<Vec<PathBuf>>,
        WatchFailure,
    ) {
        let (event_tx, event_rx) = mpsc::channel();
        let (called_tx, called_rx) = mpsc::channel();
        let (failure_tx, failure_rx) = oneshot::channel();
        let ignore = WatchIgnore::new(vec![PathBuf::from("/proj/dist")]);
        std::thread::spawn(move || {
            run_loop(
                &event_rx,
                &ignore,
                Duration::from_millis(50),
                move |changed| {
                    if panic_on_call {
                        panic!("テスト用の panic");
                    }
                    called_tx.send(changed.to_vec()).unwrap();
                },
                failure_tx,
            );
        });
        (event_tx, called_rx, WatchFailure { rx: failure_rx })
    }

    fn event(kind: EventKind, path: &str) -> notify::Result<Event> {
        Ok(Event::new(kind).add_path(PathBuf::from(path)))
    }

    #[test]
    fn 読んだだけのイベントではコールバックを呼ばない() {
        let (tx, called, _failure) = spawn_loop(false);
        tx.send(event(
            EventKind::Access(AccessKind::Open(AccessMode::Any)),
            "/proj/content/a.md",
        ))
        .unwrap();
        tx.send(event(
            EventKind::Access(AccessKind::Close(AccessMode::Read)),
            "/proj/content/a.md",
        ))
        .unwrap();
        assert!(called.recv_timeout(Duration::from_millis(300)).is_err());
    }

    #[test]
    fn 連続した変更は_1_回にまとめ_除外パスを落として渡す() {
        use notify::event::{DataChange, ModifyKind};
        let (tx, called, _failure) = spawn_loop(false);
        let modify = || EventKind::Modify(ModifyKind::Data(DataChange::Any));
        tx.send(event(modify(), "/proj/content/b.md")).unwrap();
        tx.send(event(modify(), "/proj/content/a.md")).unwrap();
        tx.send(event(modify(), "/proj/content/a.md")).unwrap();
        tx.send(event(modify(), "/proj/dist/index.html")).unwrap();
        let changed = called.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(
            changed,
            vec![
                PathBuf::from("/proj/content/a.md"),
                PathBuf::from("/proj/content/b.md"),
            ]
        );
        assert!(called.recv_timeout(Duration::from_millis(300)).is_err());
    }

    #[test]
    fn コールバックの_panic_は合図で知らせて監視を止める() {
        use notify::event::{DataChange, ModifyKind};
        let (tx, _called, failure) = spawn_loop(true);
        tx.send(event(
            EventKind::Modify(ModifyKind::Data(DataChange::Any)),
            "/proj/content/a.md",
        ))
        .unwrap();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        // timeout はランタイムの中で作る（外で作ると reactor が無く panic する）
        let message = runtime
            .block_on(async { tokio::time::timeout(Duration::from_secs(5), failure.wait()).await })
            .expect("panic の合図が届かない");
        assert!(message.contains("テスト用の panic"), "{message}");
    }

    #[test]
    fn 監視が正常に終わったときは合図を出さない() {
        let (tx, _called, failure) = spawn_loop(false);
        // 送り手が消える = watcher の drop と同じ。監視スレッドは抜けるが panic ではない
        drop(tx);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let waited = runtime.block_on(async {
            tokio::time::timeout(Duration::from_millis(300), failure.wait()).await
        });
        assert!(waited.is_err(), "正常終了で合図が出た: {waited:?}");
    }

    /// 実際のファイルシステムで、読むだけでは呼ばれず書けば呼ばれることを確かめる
    /// （Linux では inotify の open イベントが届く経路そのもの）。
    /// `tempfile::tempdir()` の既定名は `.tmpXXXX` なので、ルートの祖先に隠し
    /// ディレクトリがある配置の確認も兼ねる
    #[test]
    fn 実ファイルを読むだけでは呼ばれず_書けば呼ばれる() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("proj");
        std::fs::create_dir(&root).unwrap();
        let root = root.canonicalize().unwrap();
        let file = root.join("a.md");
        std::fs::write(&file, "# a\n").unwrap();
        // 監視開始より前の作成イベントを拾わないよう間を置く（FSEvents の遅延対策）
        std::thread::sleep(Duration::from_millis(200));

        let (called_tx, called_rx) = mpsc::channel();
        let _handle = watch(
            std::slice::from_ref(&root),
            WatchIgnore::default(),
            Duration::from_millis(50),
            move |changed| {
                let _ = called_tx.send(changed.to_vec());
            },
        )
        .unwrap();

        for _ in 0..5 {
            let _ = std::fs::read_to_string(&file).unwrap();
        }
        assert!(
            called_rx.recv_timeout(Duration::from_millis(500)).is_err(),
            "読んだだけで呼ばれた"
        );

        std::fs::write(&file, "# a\n\n本文\n").unwrap();
        let changed = called_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("書いても呼ばれない");
        assert!(changed.iter().any(|p| p.ends_with("a.md")), "{changed:?}");
    }

    /// 相対パスで監視しても、変更パスは絶対パスで届き、相対で渡した除外先（出力ディレクトリ）の
    /// 変更では呼ばれない（notify 9 はイベントのパスを登録した形のまま返す。PR #131 のレビュー指摘）。
    /// カレントディレクトリからの相対パスを作るので、ドライブをまたぎうる Windows では行わない
    #[cfg(unix)]
    #[test]
    fn 相対パスで監視しても除外先を除き変更パスは絶対パスで届く() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("proj");
        std::fs::create_dir_all(root.join("dist")).unwrap();
        let root = root.canonicalize().unwrap();
        // カレントディレクトリ（テストでは crate のディレクトリ）から root への相対パス
        let cwd = std::env::current_dir().unwrap();
        let up = cwd.components().count() - 1;
        let relative: PathBuf = std::iter::repeat_n(Path::new(".."), up)
            .collect::<PathBuf>()
            .join(root.strip_prefix("/").unwrap());
        assert!(relative.is_relative());
        std::thread::sleep(Duration::from_millis(200));

        let (called_tx, called_rx) = mpsc::channel();
        let _handle = watch(
            std::slice::from_ref(&relative),
            WatchIgnore::new(vec![relative.join("dist")]),
            Duration::from_millis(50),
            move |changed| {
                let _ = called_tx.send(changed.to_vec());
            },
        )
        .unwrap();

        std::fs::write(root.join("dist").join("index.html"), "x").unwrap();
        assert!(
            called_rx.recv_timeout(Duration::from_millis(500)).is_err(),
            "除外先（dist）の変更で呼ばれた"
        );

        std::fs::write(root.join("a.md"), "# a\n").unwrap();
        let changed = called_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("書いても呼ばれない");
        assert!(
            changed.iter().all(|p| p.is_absolute()),
            "変更パスが絶対パスでない: {changed:?}"
        );
        assert!(changed.iter().any(|p| p.ends_with("a.md")), "{changed:?}");
    }

    /// Windows では `canonicalize` が `\\?\` の付いたパスを返し、その中の `.` と `..` の扱いが
    /// Unix と違うので、Unix だけで確かめる（Windows の照合は setoka-cli の監視の結合テストが通る）
    #[cfg(unix)]
    #[test]
    fn 解決は既にある祖先まで_os_に任せ_無い部分を字句的につなぐ() {
        let tmp = tempfile::tempdir().unwrap();
        let real = tmp.path().canonicalize().unwrap();
        std::fs::create_dir(real.join("site")).unwrap();
        // 既にあるパスは canonicalize と同じ
        assert_eq!(resolve(&real.join("site").join(".")), real.join("site"));
        // まだ無い部分（dist）は字句的につなぎ、無い部分の `..` は 1 つ戻る
        assert_eq!(
            resolve(&real.join("site").join("dist")),
            real.join("site").join("dist")
        );
        assert_eq!(
            resolve(&real.join("site").join("dist").join("..").join("out")),
            real.join("site").join("out")
        );
    }

    /// 監視ルートに `..` が入っていても、解決した形で書いた除外先（出力ディレクトリ）の変更では
    /// 呼ばれない（PR #131 の 2 回目のレビュー指摘。Unix の `std::path::absolute` は `..` を残し、
    /// notify 9 はイベントのパスを登録した形のまま返す）。Windows の `std::path::absolute` は `..` を
    /// 解き、`\\?\` の付いたパスでは OS が `..` を解かないので、Unix だけで確かめる
    #[cfg(unix)]
    #[test]
    fn dotdot_を含むルートで監視しても正規化した除外先を除く() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("proj");
        std::fs::create_dir_all(root.join("dist")).unwrap();
        std::fs::create_dir_all(root.join("sub")).unwrap();
        let root = root.canonicalize().unwrap();
        // `<root>/sub/..` は root と同じディレクトリ
        let with_dotdot = root.join("sub").join("..");
        std::thread::sleep(Duration::from_millis(200));

        let (called_tx, called_rx) = mpsc::channel();
        let _handle = watch(
            std::slice::from_ref(&with_dotdot),
            WatchIgnore::new(vec![root.join("dist")]),
            Duration::from_millis(50),
            move |changed| {
                let _ = called_tx.send(changed.to_vec());
            },
        )
        .unwrap();

        std::fs::write(root.join("dist").join("index.html"), "x").unwrap();
        assert!(
            called_rx.recv_timeout(Duration::from_millis(500)).is_err(),
            "除外先（dist）の変更で呼ばれた"
        );

        std::fs::write(root.join("a.md"), "# a\n").unwrap();
        let changed = called_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("書いても呼ばれない");
        assert!(
            changed.iter().all(|p| p.is_absolute()),
            "変更パスが絶対パスでない: {changed:?}"
        );
        assert!(changed.iter().any(|p| p.ends_with("a.md")), "{changed:?}");
    }

    /// `..` の直前がシンボリックリンクのルートでは、OS が解決するディレクトリ（リンク先の隣）を
    /// 監視し、除外先もそのディレクトリの下で照合する（PR #131 の 3 回目のレビュー指摘。`..` を
    /// 字句的に解くと、リンクの隣の別のディレクトリを監視していた）
    #[cfg(unix)]
    #[test]
    fn dotdot_の直前がシンボリックリンクでも_os_が解決するディレクトリを監視する() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        // base/link → base/other/child。`base/link/..` は OS では base/other
        std::fs::create_dir_all(base.join("other").join("child")).unwrap();
        std::fs::create_dir_all(base.join("other").join("site").join("dist")).unwrap();
        // 字句的に解いたときに監視してしまう方（base/site）
        std::fs::create_dir_all(base.join("site")).unwrap();
        std::os::unix::fs::symlink(base.join("other").join("child"), base.join("link")).unwrap();
        let root = base.join("link").join("..").join("site");
        let real_site = base.join("other").join("site");
        std::thread::sleep(Duration::from_millis(200));

        let (called_tx, called_rx) = mpsc::channel();
        let _handle = watch(
            std::slice::from_ref(&root),
            WatchIgnore::new(vec![real_site.join("dist")]),
            Duration::from_millis(50),
            move |changed| {
                let _ = called_tx.send(changed.to_vec());
            },
        )
        .unwrap();

        // 字句的に解いた先（base/site）は監視していない
        std::fs::write(base.join("site").join("x.md"), "x").unwrap();
        // 解決した形で書いた除外先は除く
        std::fs::write(real_site.join("dist").join("index.html"), "x").unwrap();
        assert!(
            called_rx.recv_timeout(Duration::from_millis(500)).is_err(),
            "監視していないディレクトリか除外先の変更で呼ばれた"
        );

        std::fs::write(real_site.join("a.md"), "# a\n").unwrap();
        let changed = called_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("OS が解決するディレクトリの変更で呼ばれない");
        assert!(changed.iter().any(|p| p.ends_with("a.md")), "{changed:?}");
    }

    /// 監視ルートが入れ子（`work` と、`other/site` を指す `work/site-link`）でも、除外の判定は登録の
    /// 順に依らない（PR #131 の 4 回目のレビュー指摘。最初に前方一致したルートだけで読み替えると、
    /// `work` が先のとき `work/site-link/dist/…` がリンク先の `other/site/dist` に当たらなかった）
    #[cfg(unix)]
    #[test]
    fn 入れ子の監視ルートでも除外の判定は登録の順に依らない() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let work = base.join("work");
        let site = base.join("other").join("site");
        std::fs::create_dir_all(&work).unwrap();
        std::fs::create_dir_all(site.join("dist")).unwrap();
        std::os::unix::fs::symlink(&site, work.join("site-link")).unwrap();
        let link = work.join("site-link");
        // notify 9 は登録した形でイベントのパスを返す（リンクを経由した形）
        let event = link.join("dist").join("index.html");
        let source = link.join("a.md");

        for roots in [
            vec![work.clone(), link.clone()],
            vec![link.clone(), work.clone()],
        ] {
            let mut ignore = WatchIgnore::new(vec![site.join("dist")]);
            ignore.prepare(&roots).unwrap();
            assert!(ignore.is_ignored(&event), "{roots:?} の順で除外されない");
            assert!(
                !ignore.is_ignored(&source),
                "{roots:?} の順で原稿まで除外した"
            );
        }
    }

    /// 書いた形では除外先の下に見えても、実際は除外先の外にある原稿は除外しない（PR #131 の
    /// 5 回目の指摘）。`dist/../content` を監視したときと、除外先の中のリンクが除外先の外の原稿を
    /// 指す入れ子のルートのとき
    #[cfg(unix)]
    #[test]
    fn 書いた形で除外先の下に見えても実際に外なら除外しない() {
        let tmp = tempfile::tempdir().unwrap();
        let site = tmp.path().canonicalize().unwrap().join("site");
        std::fs::create_dir_all(site.join("dist")).unwrap();
        std::fs::create_dir_all(site.join("content")).unwrap();

        // `site/dist/../content` を監視する（OS では site/content）
        let root = site.join("dist").join("..").join("content");
        let mut ignore = WatchIgnore::new(vec![site.join("dist")]);
        ignore.prepare(std::slice::from_ref(&root)).unwrap();
        assert!(!ignore.is_ignored(&root.join("a.md")), "原稿を除外した");

        // 除外先の中のリンク `site/dist/content-link` → `site/content` を、親の site と一緒に監視する
        std::os::unix::fs::symlink(site.join("content"), site.join("dist").join("content-link"))
            .unwrap();
        let link = site.join("dist").join("content-link");
        for roots in [
            vec![site.clone(), link.clone()],
            vec![link.clone(), site.clone()],
        ] {
            let mut ignore = WatchIgnore::new(vec![site.join("dist")]);
            ignore.prepare(&roots).unwrap();
            assert!(
                !ignore.is_ignored(&link.join("a.md")),
                "{roots:?} の順で、リンクの先の原稿を除外した"
            );
            assert!(
                ignore.is_ignored(&site.join("dist").join("index.html")),
                "{roots:?} の順で、出力を除外しない"
            );
        }
    }

    /// 除外先そのものがシンボリックリンクでも、リンクを経由した形で届く変更を除外する（PR #131 の
    /// 6 回目の指摘。inotify は `/project/dist` → `/external/output` の変更を `/project/dist/…` で
    /// 届ける）。ルートの下の別のリンクが除外先の中を指すときも除外する
    #[cfg(unix)]
    #[test]
    fn 除外先がシンボリックリンクでもリンクを経由した変更を除外する() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let project = base.join("project");
        let output = base.join("external").join("output");
        std::fs::create_dir_all(project.join("content")).unwrap();
        std::fs::create_dir_all(&output).unwrap();
        std::fs::write(output.join("index.html"), "x").unwrap();
        std::os::unix::fs::symlink(&output, project.join("dist")).unwrap();
        // 原稿の側に、出力を指すリンクがある
        std::os::unix::fs::symlink(&output, project.join("content").join("out-link")).unwrap();

        let mut ignore = WatchIgnore::new(vec![project.join("dist")]);
        ignore.prepare(std::slice::from_ref(&project)).unwrap();
        // 既にあるファイルと、まだ無い（書き込み中・消えた）ファイルの両方
        assert!(ignore.is_ignored(&project.join("dist").join("index.html")));
        assert!(ignore.is_ignored(&project.join("dist").join("new.html")));
        assert!(ignore.is_ignored(&project.join("content").join("out-link").join("index.html")));
        // 原稿は除外しない
        assert!(!ignore.is_ignored(&project.join("content").join("a.md")));
    }

    /// 監視を始めた後に除外先がリンクとして作られても、リンクを経由した変更を除外する（PR #131 の
    /// 7 回目の指摘。除外先を始めたときに解決した形だけで比べると、`dist` がまだ無かったときの
    /// `project/dist` のままで、リンク先 `external/output` に解決した変更に当たらなかった）
    #[cfg(unix)]
    #[test]
    fn 監視中に除外先のリンクが作られても除外する() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let project = base.join("project");
        let output = base.join("external").join("output");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::create_dir_all(&output).unwrap();

        // dist がまだ無いうちに準備する
        let mut ignore = WatchIgnore::new(vec![project.join("dist")]);
        ignore.prepare(std::slice::from_ref(&project)).unwrap();
        // 後から dist を外の出力先へのリンクとして作る
        std::os::unix::fs::symlink(&output, project.join("dist")).unwrap();
        std::fs::write(output.join("index.html"), "x").unwrap();
        assert!(ignore.is_ignored(&project.join("dist").join("index.html")));
        assert!(!ignore.is_ignored(&project.join("a.md")));
    }

    /// 除外先のリンクを付け替えたら、前のリンク先の変更は除外しない（PR #131 の 8 回目の指摘。
    /// 監視を始めたときに解決した形でも比べていたので、`dist` を `build` から `out` へ付け替えた後も
    /// `build` の下の原稿の変更を捨てていた）
    #[cfg(unix)]
    #[test]
    fn 除外先のリンクを付け替えたら前のリンク先は除外しない() {
        let tmp = tempfile::tempdir().unwrap();
        let project = tmp.path().canonicalize().unwrap().join("project");
        let old_target = project.join("build");
        let new_target = project.join("out");
        std::fs::create_dir_all(&old_target).unwrap();
        std::fs::create_dir_all(&new_target).unwrap();
        let dist = project.join("dist");
        std::os::unix::fs::symlink(&old_target, &dist).unwrap();

        let mut ignore = WatchIgnore::new(vec![dist.clone()]);
        ignore.prepare(std::slice::from_ref(&project)).unwrap();
        assert!(ignore.is_ignored(&old_target.join("a.md")));

        // dist を out へ付け替える
        std::fs::remove_file(&dist).unwrap();
        std::os::unix::fs::symlink(&new_target, &dist).unwrap();
        assert!(!ignore.is_ignored(&old_target.join("a.md")));
        assert!(ignore.is_ignored(&new_target.join("index.html")));
        assert!(ignore.is_ignored(&dist.join("index.html")));
    }

    #[test]
    fn 追加述語の除外も効く() {
        let ignore = WatchIgnore::new(vec![PathBuf::from("/proj/dist")])
            .with_extra(|path| path.to_string_lossy().contains("/target/"));
        assert!(ignore.is_ignored(Path::new("/proj/target/debug/setoka")));
        assert!(!ignore.is_ignored(Path::new("/proj/content/target.md")));
    }
}
