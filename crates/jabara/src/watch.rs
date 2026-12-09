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
    /// 監視ルート（[`watch`] が設定する）。隠しディレクトリの判定はここからの
    /// 相対パスで行う
    roots: Vec<PathBuf>,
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
        if self.dirs.iter().any(|dir| path.starts_with(dir)) {
            return true;
        }
        let rel = self
            .roots
            .iter()
            .find_map(|root| path.strip_prefix(root).ok())
            .unwrap_or(path);
        if rel.components().any(|c| {
            c.as_os_str()
                .to_str()
                .is_some_and(|name| name.starts_with('.') && name.len() > 1)
        }) {
            return true;
        }
        self.extra.as_ref().is_some_and(|f| f(path))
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
/// `paths` と `ignore` の除外先は、同じ規則（[`normalize`]。カレントディレクトリから絶対パスにし、
/// `.` と `..` を字句的に解く）で正規化してから使う（コールバックが受け取る変更パスも正規化した
/// ルートの下の絶対パス）。notify 9 はイベントのパスを登録した形のまま返すので、相対のルートや
/// `..` を含むルートを渡すと、変更パスが正規化した除外先（出力ディレクトリ）に前方一致せず、
/// 再ビルドが連鎖していた（PR #131 のレビュー指摘 2 回。notify 8 の inotify も `current_dir` に
/// つなぐだけで `..` は残していた）。シンボリックリンクは解かないので、除外先はルートと同じ
/// 経路で書く
pub fn watch(
    paths: &[PathBuf],
    mut ignore: WatchIgnore,
    debounce: Duration,
    on_change: impl FnMut(&[PathBuf]) + Send + 'static,
) -> Result<WatchHandle, ServerError> {
    let paths = paths
        .iter()
        .map(|path| normalize(path))
        .collect::<Result<Vec<_>, _>>()?;
    ignore.dirs = ignore
        .dirs
        .iter()
        .map(|dir| normalize(dir))
        .collect::<Result<Vec<_>, _>>()?;
    ignore.roots = paths.clone();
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

/// パスを、カレントディレクトリからの絶対パスにし、`.` と `..` を字句的に解く（ファイルシステムは
/// 見ないので、存在しないパスも正規化できる。シンボリックリンクは解かない）。Unix の
/// `std::path::absolute` は `..` を残すので、ここで解く（Windows は `absolute` が解く）
fn normalize(path: &Path) -> std::io::Result<PathBuf> {
    let absolute = std::path::absolute(path)?;
    let mut out = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            // ルートより上へは出ない（`PathBuf::pop` はルートでは何もしない）
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    Ok(out)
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

    #[test]
    fn 正規化は絶対パスにして_dot_と_dotdot_を字句的に解く() {
        let cwd = std::env::current_dir().unwrap();
        assert_eq!(
            normalize(Path::new("a/../b/./c")).unwrap(),
            cwd.join("b").join("c")
        );
        let root = cwd.ancestors().last().unwrap().to_path_buf();
        // ルートより上へは出ない
        let deep: PathBuf =
            std::iter::repeat_n(Path::new(".."), cwd.components().count() + 3).collect();
        assert_eq!(normalize(&cwd.join(deep)).unwrap(), root);
        let already = normalize(&cwd).unwrap();
        assert_eq!(normalize(&already).unwrap(), already);
    }

    /// 監視ルートに `..` が入っていても、正規化した除外先（出力ディレクトリ）の変更では呼ばれず、
    /// 変更パスは正規化したルートの下で届く（PR #131 の 2 回目のレビュー指摘。Unix の
    /// `std::path::absolute` は `..` を残し、notify 9 はイベントのパスを登録した形のまま返す）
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
            changed.iter().all(|p| p.starts_with(&root)),
            "変更パスが正規化したルートの下でない: {changed:?}"
        );
        assert!(changed.iter().any(|p| p.ends_with("a.md")), "{changed:?}");
    }

    #[test]
    fn 追加述語の除外も効く() {
        let ignore = WatchIgnore::new(vec![PathBuf::from("/proj/dist")])
            .with_extra(|path| path.to_string_lossy().contains("/target/"));
        assert!(ignore.is_ignored(Path::new("/proj/target/debug/setoka")));
        assert!(!ignore.is_ignored(Path::new("/proj/content/target.md")));
    }
}
