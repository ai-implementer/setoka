//! ビルドした `hebesu` を子プロセスで動かすテスト
#![allow(clippy::disallowed_methods)]

use std::path::Path;
use std::process::{Command, Stdio};

struct Run {
    code: Option<i32>,
    out: String,
    err: String,
}

fn hebesu(dir: &Path, args: &[&str]) -> Run {
    let o = Command::new(env!("CARGO_BIN_EXE_hebesu"))
        .current_dir(dir)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    Run {
        code: o.status.code(),
        out: String::from_utf8(o.stdout).unwrap(),
        err: String::from_utf8(o.stderr).unwrap(),
    }
}

fn project(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (rel, text) in files {
        let path = dir.path().join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    dir
}

#[test]
fn ゆれを位置付きで報告し終了コード_1() {
    let dir = project(&[
        ("a.md", "# 題\n\nここの ｻｰﾊﾞ は `ｻｰﾊﾞ` です。\n"),
        ("b.txt", "Ｒｕｓｔ と `ｶﾅ`\n"),
    ]);
    let run = hebesu(dir.path(), &[]);
    assert_eq!(run.code, Some(1), "{}", run.err);
    let lines: Vec<&str> = run.out.lines().collect();
    assert_eq!(lines.len(), 3, "{}", run.out);
    assert!(
        lines[0].starts_with("a.md:3:5: warning[halfwidth-kana] "),
        "{}",
        run.out
    );
    assert!(lines[1].starts_with("b.txt:1:1: warning[fullwidth-alphanumeric] "));
    assert!(
        lines[2].starts_with("b.txt:1:9: warning[halfwidth-kana] "),
        "素のテキストは全体を見る"
    );
    assert!(
        run.err.contains("表記ゆれ 3 件（2 ファイルを検査）"),
        "{}",
        run.err
    );
}

#[test]
fn 問題が無ければ_0_実行できなければ_2() {
    let dir = project(&[("a.md", "普通の文章です。\n")]);
    let run = hebesu(dir.path(), &["a.md"]);
    assert_eq!((run.code, run.out.as_str()), (Some(0), ""), "{}", run.err);
    for args in [&["none.md"][..], &["--config", "none.toml"], &["--unknown"]] {
        assert_eq!(hebesu(dir.path(), args).code, Some(2), "{args:?}");
    }
    std::fs::write(dir.path().join("hebesu.toml"), "[term]\n").unwrap();
    let run = hebesu(dir.path(), &[]);
    assert_eq!(run.code, Some(2));
    assert!(run.err.contains("hebesu.toml:1:"), "{}", run.err);
}

#[test]
fn 設定の辞書とルールを使い_長音符は全部のファイルで数える() {
    let dir = project(&[
        (
            "hebesu.toml",
            "[terms]\n\"データベース\" = [\"DB\"]\n\n[rules]\nfullwidth-alphanumeric = false\n",
        ),
        ("a.md", "DB と １２３\n\nユーザーとユーザー\n"),
        ("b.md", "ユーザが居る\n"),
    ]);
    let run = hebesu(dir.path(), &[]);
    assert!(
        run.out.contains("a.md:1:1: warning[term-variant]"),
        "{}",
        run.out
    );
    assert!(
        run.out.contains("b.md:1:1: warning[katakana-choon]"),
        "{}",
        run.out
    );
    assert!(!run.out.contains("fullwidth"), "{}", run.out);
}

#[test]
fn fix_は直して書き戻し_コードには触れず_2_回目は書かない() {
    let source = "---\ntitle: ｻｰﾊﾞ\n---\r\n\r\n\\* ｻｰﾊﾞ と `ｻｰﾊﾞ` &amp; ＡＢＣ\r\n";
    let dir = project(&[
        ("hebesu.toml", "[terms]\n\"サーバー\" = [\"サーバ\"]\n"),
        ("a.md", source),
        ("same.md", "そのまま\n"),
    ]);
    let run = hebesu(dir.path(), &["--fix"]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    assert!(run.err.contains("（1 ファイル）"), "{}", run.err);
    let path = dir.path().join("a.md");
    // 半角カナを直した「サーバ」が、辞書でもう一度直る
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "---\ntitle: ｻｰﾊﾞ\n---\r\n\r\n\\* サーバー と `ｻｰﾊﾞ` &amp; ABC\r\n"
    );
    let mtime = |p: &Path| std::fs::metadata(p).unwrap().modified().unwrap();
    let before = mtime(&path);
    assert!(
        hebesu(dir.path(), &["--fix"])
            .err
            .contains("0 件を直しました（0 ファイル）")
    );
    assert_eq!(before, mtime(&path));
}

#[test]
fn fix_で決められないゆれは残って_1() {
    let dir = project(&[("a.md", "ユーザーとユーザ\n")]);
    let run = hebesu(dir.path(), &["--fix"]);
    assert_eq!(run.code, Some(1), "{}", run.err);
    assert_eq!(run.out.lines().count(), 2, "{}", run.out);
    assert_eq!(
        std::fs::read_to_string(dir.path().join("a.md")).unwrap(),
        "ユーザーとユーザ\n"
    );
}

#[cfg(unix)]
#[test]
fn fix_はリンクを残して指す先を書き換える() {
    let dir = project(&[("real/a.md", "ＡＢＣ\n")]);
    let link = dir.path().join("link.md");
    std::os::unix::fs::symlink(dir.path().join("real/a.md"), &link).unwrap();
    assert_eq!(hebesu(dir.path(), &["--fix", "link.md"]).code, Some(0));
    assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(std::fs::read_to_string(&link).unwrap(), "ABC\n");
}

/// 同じファイルを別の書き方で 2 回指しても、1 回だけ検査・修正する（PR #161 のレビュー指摘）
#[test]
fn 同じファイルを相対パスと絶対パスで指しても_1_回だけ数える() {
    let dir = project(&[
        ("pair/a.md", "サーバ\n"),
        ("pair/b.md", "サーバー\n"),
        ("c.md", "ＡＢＣ\n"),
    ]);
    let absolute = dir.path().join("pair/a.md");
    let run = hebesu(dir.path(), &["--fix", "pair", absolute.to_str().unwrap()]);
    assert_eq!(run.code, Some(1), "1 対 1 なので決められない: {}", run.err);
    assert_eq!(run.out.lines().count(), 2, "{}", run.out);
    let read = |rel: &str| std::fs::read_to_string(dir.path().join(rel)).unwrap();
    assert_eq!(
        (read("pair/a.md"), read("pair/b.md")),
        ("サーバ\n".into(), "サーバー\n".into())
    );

    let absolute = dir.path().join("c.md");
    let run = hebesu(dir.path(), &["--fix", "c.md", absolute.to_str().unwrap()]);
    assert_eq!(
        (run.code, read("c.md")),
        (Some(0), "ABC\n".into()),
        "{}",
        run.err
    );
}

/// 直すと Markdown の構造が変わるものは残して知らせる（PR #161 のレビュー指摘）
#[test]
fn fix_で構造が変わるものは残して_1() {
    let source = "**100%**ＡＢＣ\n\n１. 概要\n";
    let dir = project(&[("a.md", source)]);
    let run = hebesu(dir.path(), &["--fix"]);
    assert_eq!(run.code, Some(1), "{}", run.err);
    assert!(run.err.contains("うち 2 件は、直すと"), "{}", run.err);
    let read = std::fs::read_to_string(dir.path().join("a.md")).unwrap();
    assert_eq!(read, source);
}

/// 辞書が互いを指していると直し終わらない。書かずに止める
#[test]
fn 循環する辞書はファイルを変えずに_2() {
    let dir = project(&[
        (
            "hebesu.toml",
            "[terms]\n\"いぬ\" = [\"ねこ\"]\n\"ねこ\" = [\"いぬ\"]\n",
        ),
        ("a.md", "いぬ\n"),
    ]);
    let run = hebesu(dir.path(), &["--fix"]);
    assert_eq!(run.code, Some(2), "{}", run.err);
    let read = std::fs::read_to_string(dir.path().join("a.md")).unwrap();
    assert_eq!(read, "いぬ\n");
}

/// リンクの名前に拡張子が無くても、指す先が Markdown なら Markdown として読む（PR #161 のレビュー指摘）
#[cfg(unix)]
#[test]
fn 拡張子の無いリンクから指しても_markdown_として読む() {
    let dir = project(&[("README.md", "---\ntitle: ＡＢＣ\n---\n\n`ＡＢＣ` ＡＢＣ\n")]);
    std::os::unix::fs::symlink("README.md", dir.path().join("README")).unwrap();
    assert_eq!(hebesu(dir.path(), &["--fix", "README"]).code, Some(0));
    let read = std::fs::read_to_string(dir.path().join("README.md")).unwrap();
    assert_eq!(read, "---\ntitle: ＡＢＣ\n---\n\n`ＡＢＣ` ABC\n");
}

/// 標準エラー出力の読み手が先に閉じても、終了コードは検査の結果のまま
#[cfg(unix)]
#[test]
fn 標準エラー出力が閉じていても止まらない() {
    let dir = project(&[("a.md", "ＡＢＣ\n")]);
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let status = Command::new(env!("CARGO_BIN_EXE_hebesu"))
        .current_dir(dir.path())
        .stdout(Stdio::null())
        .stderr(writer)
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(1));
}

/// 自分自身への相対リンクが指す見出しは直さない（PR #161 のレビュー指摘）
#[test]
fn fix_は自分自身へのリンクが指す見出しを残す() {
    let source = "# 題\n\n## ＡＰＩ\n\n[見る](./page.md#ａｐｉ)\n";
    let dir = project(&[
        ("page.md", source),
        ("b.md", "## ＡＰＩ\n\n[別](c.md#ａｐｉ)\n"),
    ]);
    assert_eq!(hebesu(dir.path(), &["--fix"]).code, Some(1));
    let read = |rel: &str| std::fs::read_to_string(dir.path().join(rel)).unwrap();
    assert_eq!(read("page.md"), source);
    assert_eq!(read("b.md"), "## API\n\n[別](c.md#ａｐｉ)\n");
}

/// 素のテキストの URL は、`**`・`~~` があっても次の空白まで変えない（PR #161 のレビュー指摘）
#[test]
fn 素のテキストの_url_は空白まで変えない() {
    let source = "**file:///tmp/~~old~~/資料Ａ.pdf** と s3://b/**/Ａ ";
    let dir = project(&[("a.txt", &format!("{source}Ｂ\n"))]);
    assert_eq!(hebesu(dir.path(), &["--fix"]).code, Some(0));
    let read = std::fs::read_to_string(dir.path().join("a.txt")).unwrap();
    assert_eq!(read, format!("{source}B\n"));
}
