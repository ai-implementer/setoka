//! 配信しないコマンドの結合テスト（v0.22 Phase 101。10-12 レビューの R10）。
//! 終了コードの規約（0 = 成功 / 1 = 違反あり / 2 = 実行エラー）と出力の要点を、
//! ビルドした setoka で確かめる

// 結合テストは書き込みの口の縛り（ワークスペースの clippy.toml。v0.22 Phase 106）の対象外
#![allow(clippy::disallowed_methods)]

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use common::Project;

#[test]
fn check_は問題が無ければ_0_リンク切れで_1_設定の誤りで_2() {
    let project = Project::new();
    let ok = project.run(&["check"]).expect(0);
    assert!(ok.stdout.contains("問題ありません"), "{}", ok.stdout);

    project.write("content/index.md", "# トップ\n\n[壊れたリンク](nai.md)\n");
    let broken = project.run(&["check"]).expect(1);
    assert!(
        broken.stdout.contains("error[broken-link]") && broken.stdout.contains("nai.md"),
        "{}",
        broken.stdout
    );

    project.write("setoka.toml", "[site]\ntitle = \"テスト\"\nnai = 1\n");
    let config = project.run(&["check"]).expect(2);
    assert!(
        config.stderr.contains("setoka.toml:3:1") && config.stderr.contains("site.nai"),
        "{}",
        config.stderr
    );
}

#[test]
fn lint_は表記ゆれで_1_fix_で直し_2_回目は書き込まない() {
    let project = Project::new();
    project.write("content/index.md", "# トップ\n\nＲｕｓｔで書く。\n");
    let found = project.run(&["lint"]).expect(1);
    assert!(
        found.stdout.contains("warning[fullwidth-alphanumeric]"),
        "{}",
        found.stdout
    );

    let fixed = project.run(&["lint", "--fix"]).expect(0);
    assert!(
        fixed.stdout.contains("1 件を自動修正しました"),
        "{}",
        fixed.stdout
    );
    assert_eq!(
        project.read("content/index.md"),
        "# トップ\n\nRustで書く。\n"
    );

    // 直すものが無ければ書き込まない（mtime を汚さない）
    let mtime = || {
        std::fs::metadata(project.path("content/index.md"))
            .unwrap()
            .modified()
            .unwrap()
    };
    let before = mtime();
    let again = project.run(&["lint", "--fix"]).expect(0);
    assert!(!again.stdout.contains("修正:"), "{}", again.stdout);
    assert_eq!(mtime(), before);
}

#[test]
fn search_はビルドした索引から探し_索引が無ければ_2() {
    let project = Project::new();
    project.write(
        "content/index.md",
        "# トップ\n\nライブリロードの説明です。\n",
    );
    let missing = project.run(&["search", "ライブリロード"]).expect(2);
    assert!(
        missing.stderr.contains("setoka build"),
        "{}",
        missing.stderr
    );

    project.run(&["build"]).expect(0);
    let hit = project.run(&["search", "ライブリロード"]).expect(0);
    assert!(
        hit.stdout.contains("全 1 件") && hit.stdout.contains("トップ"),
        "{}",
        hit.stdout
    );
    let none = project.run(&["search", "存在しない語句"]).expect(0);
    assert!(
        none.stdout.contains("一致するページはありませんでした"),
        "{}",
        none.stdout
    );
}

#[test]
fn llms_は_dist_無しで_llms_txt_を標準出力に出す() {
    let project = Project::new();
    let index = project.run(&["llms"]).expect(0);
    assert!(
        index.stdout.starts_with("# テスト\n") && index.stdout.contains("- [トップ]("),
        "{}",
        index.stdout
    );
    let full = project.run(&["llms", "--full"]).expect(0);
    assert!(full.stdout.contains("版その一"), "{}", full.stdout);
    assert!(!project.exists("dist"));
}

#[test]
fn build_drafts_は_draft_のページも出し_外して作り直すと消える() {
    let project = Project::new();
    project.write(
        "content/wip.md",
        "---\ndraft: true\n---\n\n# 下書き\n\n書きかけ。\n",
    );
    project.run(&["build"]).expect(0);
    assert!(!project.exists("dist/wip/index.html"));

    project.run(&["build", "--drafts"]).expect(0);
    assert!(project.read("dist/wip/index.html").contains("書きかけ。"));

    // 前回の出力に残った draft のページは、次の通常のビルドが掃除する
    project.run(&["build"]).expect(0);
    assert!(!project.exists("dist/wip/index.html"));
    assert!(project.exists("dist/index.html"));
}

/// dist の中身（相対パス → バイト列）
fn dist_files(project: &Project) -> BTreeMap<String, Vec<u8>> {
    fn walk(dir: &Path, base: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, base, out);
            } else {
                let rel = path.strip_prefix(base).unwrap().display().to_string();
                out.insert(rel, fs::read(&path).unwrap());
            }
        }
    }
    let dist = project.path("dist");
    let mut out = BTreeMap::new();
    walk(&dist, &dist, &mut out);
    out
}

/// 本文 HTML のキャッシュは、描画のときに読んだ外部ファイルが変わったら使わない（v0.24 Phase 116）。
/// 参照先だけを変える・消す・戻す・参照を増減する、のどの後でも、通常の再ビルドの dist が `--force` と
/// 1 バイトも違わない
#[test]
fn 参照先だけを変えた再ビルドは_force_と同じ出力になる() {
    let project = Project::new();
    let spec = |title: &str, reference: &str| {
        format!(
            "openapi: 3.0.3\ninfo:\n  title: {title}\n  version: '1'\npaths:\n  /u:\n    get:\n      \
             responses:\n        '200':\n          description: ok\n          content:\n            \
             application/json:\n              schema:\n                $ref: '{reference}'\n"
        )
    };
    let user = |text: &str| {
        format!(
            "User:\n  type: object\n  properties:\n    name:\n      $ref: 'name.yaml#/Name'\n    \
             note:\n      type: string\n      description: {text}\n"
        )
    };
    let name = |text: &str| format!("Name:\n  type: string\n  description: {text}\n");
    let extra = |text: &str| format!("Extra:\n  type: string\n  description: {text}\n");
    project.write("src/a.rs", "fn one() {}\nfn two() {}\n");
    project.write("snippets/note.md", "断片その一\n");
    project.write(
        "specs/api.yaml",
        &spec("仕様その一", "schemas/user.yaml#/User"),
    );
    project.write("specs/schemas/user.yaml", &user("説明その一"));
    project.write("specs/schemas/name.yaml", &name("名前その一"));
    project.write(
        "content/code.md",
        "# コード\n\n```rust file=\"src/a.rs\" lines=1\n```\n",
    );
    project.write(
        "content/fragment.md",
        "# 断片\n\n```include file=\"snippets/note.md\"\n```\n",
    );
    project.write(
        "content/api.md",
        "# 仕様\n\n```openapi\nfile: specs/api.yaml\n```\n",
    );
    let inline = spec("原稿の中の仕様", "specs/schemas/user.yaml#/User");
    project.write(
        "content/inline.md",
        &format!("# 直書き\n\n```openapi\n{inline}```\n"),
    );
    project.run(&["build"]).expect(0);

    // 1 つ変えるたびに、通常の再ビルドと --force の dist を比べる
    let check = |what: &str, page: &str, expected: &str| {
        project.run(&["build"]).expect(0);
        let incremental = dist_files(&project);
        let html = project.read(&format!("dist/{page}/index.html"));
        assert!(
            html.contains(expected),
            "{what}: {page} に「{expected}」が無い"
        );
        project.run(&["build", "--force"]).expect(0);
        let forced = dist_files(&project);
        let differ: Vec<_> = incremental
            .keys()
            .chain(forced.keys())
            .filter(|rel| incremental.get(*rel) != forced.get(*rel))
            .collect();
        assert!(differ.is_empty(), "{what}: --force と違う: {differ:?}");
    };

    project.write("src/a.rs", "fn first() {}\nfn two() {}\n");
    check("コード引用の参照先", "code", "first");
    project.write("snippets/note.md", "断片その二\n");
    check("断片の参照先", "fragment", "断片その二");
    project.write(
        "specs/api.yaml",
        &spec("仕様その二", "schemas/user.yaml#/User"),
    );
    check("仕様の file:", "api", "仕様その二");
    project.write("specs/schemas/user.yaml", &user("説明その二"));
    check("仕様の中の $ref", "api", "説明その二");
    project.write("specs/schemas/user.yaml", &user("説明その三"));
    check("原稿に書いた仕様の $ref", "inline", "説明その三");
    project.write("specs/schemas/name.yaml", &name("名前その二"));
    check("$ref の先のファイルの $ref", "api", "名前その二");
    project.write("specs/schemas/name.yaml", &name("名前その三"));
    check("原稿に書いた仕様の、先の先の $ref", "inline", "名前その三");

    // 消すとエラーの表示になり、戻すと元の表示に戻る
    for (rel, page) in [
        ("src/a.rs", "code"),
        ("snippets/note.md", "fragment"),
        ("specs/api.yaml", "api"),
        ("specs/schemas/name.yaml", "inline"),
    ] {
        let html = || project.read(&format!("dist/{page}/index.html"));
        let (text, before) = (project.read(rel), html());
        fs::remove_file(project.path(rel)).unwrap();
        check(&format!("{rel} を消した"), page, "");
        assert_ne!(before, html(), "{rel} を消しても {page} が変わらない");
        project.write(rel, &text);
        check(&format!("{rel} を戻した"), page, "");
        assert_eq!(before, html(), "{rel} を戻しても {page} が戻らない");
    }

    // 参照先のファイルが、別のファイルを新しく参照する・参照をやめる
    project.write("specs/schemas/extra.yaml", &extra("追加その一"));
    project.write(
        "specs/api.yaml",
        &spec("仕様その三", "schemas/extra.yaml#/Extra"),
    );
    check("参照先を増やした", "api", "追加その一");
    project.write("specs/schemas/extra.yaml", &extra("追加その二"));
    check("増えた参照先を変えた", "api", "追加その二");
    project.write(
        "specs/api.yaml",
        "openapi: 3.0.3\ninfo:\n  title: 参照なし\n  version: '1'\npaths: {}\n",
    );
    check("参照をやめた", "api", "参照なし");
    fs::remove_file(project.path("specs/schemas/extra.yaml")).unwrap();
    check("使わなくなったファイルを消した", "api", "参照なし");
}

/// 読めない参照の警告は、キャッシュのある 2 回目以降のビルドでも出る。`-v` は段階ごとの時間も出す
#[test]
fn 読めない参照の警告は_2_回目のビルドでも出る() {
    let project = Project::new();
    project.write(
        "content/code.md",
        "# コード\n\n```rust file=\"src/missing.rs\"\n```\n",
    );
    for turn in 1..=2 {
        let run = project.run(&["build", "-v"]).expect(0);
        assert!(
            run.stderr
                .contains("参照ファイル src/missing.rs を読めません"),
            "{turn} 回目: {}",
            run.stderr
        );
        assert!(run.stderr.contains("段階ごとの時間"), "{}", run.stderr);
    }
}

/// 取り込んだ Markdown 断片の中のリンク切れの警告は、2 回目以降のビルドでも出る（外部ファイルを読むページも
/// 本文をキャッシュするようにしたとき、2 回目から黙っていた。PR #154 のレビュー指摘）
#[test]
fn 断片の中のリンク切れの警告は_2_回目のビルドでも出る() {
    let project = Project::new();
    project.write("snippets/note.md", "[無いページ](missing.md)\n");
    project.write(
        "content/fragment.md",
        "# 断片\n\n```include file=\"snippets/note.md\"\n```\n",
    );
    let warning = "リンク先の Markdown が見つかりません";
    for turn in 1..=2 {
        let run = project.run(&["build"]).expect(0);
        assert!(run.stderr.contains(warning), "{turn} 回目: {}", run.stderr);
    }
    // 断片を直せば警告は消える
    project.write("snippets/note.md", "[トップ](index.md)\n");
    let run = project.run(&["build"]).expect(0);
    assert!(!run.stderr.contains(warning), "{}", run.stderr);
}

/// Mermaid の図の書き間違いは check が warning で知らせ、抑制できる（v0.24 Phase 117）。lint は評価しないので、
/// 抑制を「使われていない」と報告しない。Mermaid を無効にしたプロジェクトでは見ない
#[test]
fn check_は_mermaid_の図の書き間違いを知らせ_抑制できる() {
    let project = Project::new();
    let figure = "```mermaid\nflowchart TD\n    A[開始 --> B\n```\n";
    project.write("content/flow.md", &format!("# 図\n\n{figure}"));
    let run = project.run(&["check"]).expect(1);
    assert!(
        run.stdout.contains("warning[mermaid-syntax]") && run.stdout.contains("flow.md:3"),
        "{}",
        run.stdout
    );
    project.run(&["lint"]).expect(0);

    project.write(
        "content/flow.md",
        &format!("---\nlintDisable: [mermaid-syntax]\n---\n\n# 図\n\n{figure}"),
    );
    project.run(&["check"]).expect(0);
    project.run(&["lint"]).expect(0);

    project.write("content/flow.md", &format!("# 図\n\n{figure}"));
    project.write(
        "setoka.toml",
        "[site]\ntitle = \"テスト\"\n\n[markdown.mermaid]\nenabled = false\n",
    );
    project.run(&["check"]).expect(0);
    // 無効にしたときに残っている抑制を「使われていない」と報告しない（PR #156 のレビュー指摘）
    for text in [
        format!("---\nlintDisable: [mermaid-syntax]\n---\n\n# 図\n\n{figure}"),
        format!("# 図\n\n<!-- setoka-lint-disable-next-line mermaid-syntax -->\n{figure}"),
    ] {
        project.write("content/flow.md", &text);
        project.run(&["check"]).expect(0);
    }
}

/// リンクされている見出しは直さない（アンカーが変わってリンクが切れる）。自分自身への相対リンク・別のページ・
/// ルート絶対のどれも見る。リンクされていない見出しは直す（PR #161 のレビュー指摘）
#[test]
fn lint_fix_はリンクされている見出しを直さない() {
    let project = Project::new();
    project.write(
        "content/guide/page.md",
        "# 題\n\n## ＡＰＩ\n\n[見る](./page.md#ａｐｉ)\n\n## Ｂ\n\n## Ｃ\n\n## Ｄ\n",
    );
    project.write(
        "content/other.md",
        "# 別\n\n[B](guide/page.md#ｂ) と [C](/guide/page/#%EF%BD%83)\n",
    );
    let run = project.run(&["lint", "--fix"]).expect(1);
    assert!(run.stdout.contains("3 件は、直すと"), "{}", run.stdout);
    let page = project.read("content/guide/page.md");
    assert!(page.contains("## ＡＰＩ") && page.contains("## Ｂ") && page.contains("## Ｃ"));
    assert!(page.contains("## D"), "{page}");
    let check = project.run(&["check"]).expect(1);
    assert!(!check.stdout.contains("broken-anchor"), "{}", check.stdout);
}

/// 用語辞書が互いを指しているときは、構造のせいにしない（PR #161 のレビュー指摘）
#[test]
fn lint_fix_は循環する用語辞書を知らせる() {
    let project = Project::new();
    project.write(
        "setoka.toml",
        "[site]\ntitle = \"テスト\"\n\n[lint.terms]\n\"いぬ\" = [\"ねこ\"]\n\"ねこ\" = [\"いぬ\"]\n",
    );
    project.write("content/a.md", "# 題\n\nねこ\n");
    let run = project.run(&["lint", "--fix"]).expect(1);
    assert!(
        run.stdout.contains("互いを指していないか"),
        "{}",
        run.stdout
    );
    assert!(!run.stdout.contains("構造"), "{}", run.stdout);
}
