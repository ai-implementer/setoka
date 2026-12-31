use anyhow::Context;
use setoka_config::ResolvedConfig;

use crate::cx::Cx;

pub mod build;
pub mod check;
mod collect;
pub mod completions;
pub mod dev;
pub mod diag;
pub mod extlink;
pub mod fmt;
pub mod lint;
pub mod llms;
pub mod new;
pub mod preview;
pub mod search;
mod summary;

/// プロジェクトルートを確定して設定を読む（全コマンド共通の入口）。
///
/// `--root` があればそこを使い、**上方向探索はしない**（探索すると
/// 「指定したのに親の `setoka.toml` を拾う」事故になる）。無指定なら従来どおり
/// cwd から上方向に `setoka.toml` を探す。
///
/// 設定エラー（構文・未知キー・型不一致）は位置付きのエラーで止まる（exit 2）。
/// 読み込みは成功するが注意が要る設定（`input.dir` がルート外など）は警告ログへ出す
/// — setoka-config はログを出さないので表示はここの責務
/// （`lint` / `check` はこれに加えて診断としても報告する）
pub(crate) fn load_project(cx: &Cx) -> anyhow::Result<ResolvedConfig> {
    // `--root` 側だけ正規化しているように見えるが非対称ではない。
    // `current_dir()` はシンボリックリンク解決済みのパスを返すので、
    // 探索経路のルートは既に正規化済みの絶対パスになっている
    let root = match cx.root() {
        Some(root) => root.to_path_buf(),
        None => {
            let cwd = std::env::current_dir().context("カレントディレクトリを取得できません")?;
            setoka_config::find_project_root(&cwd)?
        }
    };
    let rc = read_config(&root)?;
    warn_config_diagnostics(&rc);
    Ok(rc)
}

/// `setoka.toml` を読み、setoka-config が知らない規則（setoka-core・setoka-render が持つ）でも値を
/// 検証する。問題は位置付きの設定エラー（exit 2）になる。
///
/// **設定を読むのはここだけ**（[`load_project`] と watch 中の読み直しの両方が通る）。
/// 以前は不正な値を使う側が黙って捨てていて、`search.page = "../search"` で検索結果
/// ページが出ないのに build も check も成功していた（10-12 レビューの R3）
pub(crate) fn read_config(
    root: &std::path::Path,
) -> Result<ResolvedConfig, setoka_config::ConfigError> {
    setoka_config::load_with(root, setting_problems)
}

/// [`read_config`] の値の検証。規則は持たず、それぞれの規則の持ち主を呼ぶ
fn setting_problems(config: &setoka_config::Config) -> Vec<setoka_config::SettingProblem> {
    let mut problems = Vec::new();
    let mut check = |key_path: &'static str, raw: &str, problem: Option<&str>| {
        if let Some(reason) = problem {
            problems.push(setoka_config::SettingProblem {
                key_path,
                message: format!("`{key_path}` の値 `{raw}` は使えません。{reason}"),
            });
        }
    };
    // 合成ページの route（空はページを作らない設定）
    for (key_path, raw) in [
        ("search.page", &config.search.page),
        ("markdown.glossary.page", &config.markdown.glossary.page),
    ] {
        check(key_path, raw, setoka_core::urlpath::synth_page_problem(raw));
    }
    let levels = &config.theme.toc.levels;
    check(
        "theme.toc.levels",
        levels,
        setoka_render::toc_levels_problem(levels),
    );
    problems
}

/// `ResolvedConfig::diagnostics` を警告ログに出す（`load_project` と watch 中の
/// 設定再読み込みが共有する）
pub(crate) fn warn_config_diagnostics(rc: &ResolvedConfig) {
    for d in &rc.diagnostics {
        tracing::warn!(
            "{}:{}:{}: {}",
            setoka_config::CONFIG_FILE_NAME,
            d.line,
            d.col,
            d.message
        );
    }
}

/// 原稿（`.md`）を書き換える（`setoka fmt` と `lint --fix` が通る唯一の書き込み口。Phase 85）。
///
/// - 同じディレクトリの一時ファイルへ書いてから rename する。書き込みの途中で止まっても
///   原稿が半端な内容で残らない。パーミッションは元のファイルから引き継ぐ
///   （シンボリックリンクの `.md` はページにならないので、リンクを実ファイルで置き換える
///   ことは無い。ハードリンクは切れる）
/// - 書く直前に、ディスクの内容が読み込んだとき（`expected`）から変わっていないかを
///   照合する。変わっていたら書かずにエラーにする（エディタの保存と重なったときに、
///   古い内容から作った結果で上書きしない）
///
/// 書き換えの実体は crate kunenbo の `rewrite_file`（v0.24 Phase 119 で移した。hebesu のコマンドと共有する）
pub(crate) fn rewrite_source(
    path: &std::path::Path,
    expected: &str,
    new: &str,
) -> anyhow::Result<()> {
    use setoka_core::output::RewriteOutcome;
    match setoka_core::output::rewrite_file(path, expected, new)
        .with_context(|| format!("{} に書き込めません", path.display()))?
    {
        RewriteOutcome::Rewritten => Ok(()),
        RewriteOutcome::Changed => anyhow::bail!(
            "{} は読み込んだ後に変更されています。書き込みを中止しました（もう一度実行してください）",
            path.display()
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::rewrite_source;

    /// 読み込んだ後にエディタ等で変わった原稿は、古い内容から作った結果で上書きしない
    /// （書き換えそのもののテストは kunenbo の `rewrite.rs`）
    #[test]
    fn 読み込み後に変わった原稿は書き換えない() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.md");
        std::fs::write(&path, "edited\n").unwrap();

        let err = rewrite_source(&path, "old\n", "new\n").unwrap_err();
        assert!(err.to_string().contains("変更されています"), "{err}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "edited\n");
        rewrite_source(&path, "edited\n", "new\n").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new\n");
    }

    /// 10-12 レビューの R3: setoka-core・setoka-render の規則で不正な値は、位置付きの設定エラー
    /// （全件）になる。以前は黙って捨てられ、build も check も成功していた
    #[test]
    fn 合成ページの_route_と_toc_の範囲の不正値は位置付きの設定エラー() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("setoka.toml"),
            "[search]\npage = \"../search\"\n\n[markdown.glossary]\npage = \"a//b\"\n\n[theme.toc]\nlevels = \"3-2\"\n",
        )
        .unwrap();
        let err = super::read_config(dir.path()).unwrap_err();
        let setoka_config::ConfigError::Invalid { issues, .. } = &err else {
            panic!("Invalid を期待: {err}");
        };
        let got: Vec<(&str, usize, usize)> = issues
            .iter()
            .map(|i| (i.key_path.as_str(), i.line, i.col))
            .collect();
        assert_eq!(
            got,
            [
                ("search.page", 2, 1),
                ("markdown.glossary.page", 5, 1),
                ("theme.toc.levels", 8, 1)
            ]
        );
        assert!(
            issues[0]
                .message
                .contains("`search.page` の値 `../search` は使えません"),
            "{}",
            issues[0].message
        );

        // 空（ページを作らない）と正しい値は通る
        std::fs::write(
            dir.path().join("setoka.toml"),
            "[search]\npage = \"\"\n\n[markdown.glossary]\npage = \"help/terms\"\n\n[theme.toc]\nlevels = \"2-4\"\n",
        )
        .unwrap();
        super::read_config(dir.path()).unwrap();
    }

    /// `"/"` は `/` を外すと空になり、以前は「作らない」と同じ扱いで build も check も成功していた
    /// （v0.20 Phase 91）。空文字だけが「作らない」
    #[test]
    fn 合成ページの_route_に_サイトのルートは設定エラー() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("setoka.toml"),
            "[search]\npage = \"/\"\n\n[markdown.glossary]\npage = \" / \"\n",
        )
        .unwrap();
        let err = super::read_config(dir.path()).unwrap_err();
        let setoka_config::ConfigError::Invalid { issues, .. } = &err else {
            panic!("Invalid を期待: {err}");
        };
        let got: Vec<(&str, usize)> = issues
            .iter()
            .map(|i| (i.key_path.as_str(), i.line))
            .collect();
        assert_eq!(got, [("search.page", 2), ("markdown.glossary.page", 5)]);
        assert!(
            issues[0]
                .message
                .contains("サイトのルート（`/`）には置けません"),
            "{}",
            issues[0].message
        );
    }
}
