//! format_document（`setoka fmt` の整形コア）のテスト。
//! 本文は normalize と同じ正規形、frontmatter はバイト温存

// 結合テストは書き込みの口の縛り（ワークスペースの clippy.toml。v0.22 Phase 106）の対象外
#![allow(clippy::disallowed_methods)]

use std::fs;

use setoka_core::{MarkdownOptions, Page, build_source_pages, format_document};

fn page_from(source: &str) -> Page {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("index.md"), source).unwrap();
    let pages = build_source_pages(dir.path(), &[], &MarkdownOptions::default()).unwrap();
    pages.into_iter().next().unwrap()
}

fn format_str(source: &str) -> String {
    format_document(
        &page_from(source),
        &MarkdownOptions::default(),
        &setoka_core::LintOptions::default(),
    )
    .unwrap()
}

/// 整形で変わらないこと。整形を見送っても原稿のまま返る（v0.24 Phase 120）ので、必ず変わる行を足して、見送っていない
/// ことも確かめる（comrak 1.5.0 が日本語の強調を壊すのに、テストが通っていた。v0.24 Phase 121）
fn assert_kept(src: &str) {
    assert_eq!(format_str(src), src);
    assert_eq!(
        format_str(&format!("{src}\n***\n")),
        format!("{src}\n-----\n")
    );
}

const SAMPLE: &str = r#"---
# コメント行も温存される
title: "引用符 付きタイトル"
order: 2
description: 説明
---


見出し
===

* アスタリスク箇条書き
* 二つ目

裸 URL: https://example.com/path
"#;

#[test]
fn frontmatter_を温存して整形する() {
    let out = format_str(SAMPLE);
    // frontmatter はコメント・クォート・キー順ごとバイト温存
    assert!(
        out.starts_with(
            "---\n# コメント行も温存される\ntitle: \"引用符 付きタイトル\"\norder: 2\ndescription: 説明\n---\n\n"
        ),
        "out:\n{out}"
    );
    // 本文は正規形（setext → ATX、`*` → `-`、裸 URL → autolink）
    assert!(out.contains("# 見出し"), "out:\n{out}");
    assert!(out.contains("- アスタリスク箇条書き"), "out:\n{out}");
    assert!(out.contains("<https://example.com/path>"), "out:\n{out}");
    assert!(
        out.ends_with('\n') && !out.ends_with("\n\n"),
        "末尾改行は 1 個"
    );
    insta::assert_snapshot!("formatted_md", out);
}

#[test]
fn 整形は冪等() {
    let once = format_str(SAMPLE);
    let twice = format_str(&once);
    assert_eq!(once, twice, "format(format(x)) == format(x)");
}

#[test]
fn frontmatter_なしでも整形できる() {
    let out = format_str("見出し\n===\n\n本文\n");
    assert_eq!(out, "# 見出し\n\n本文\n");
}

#[test]
fn 本文が空でも壊れない() {
    let out = format_str("---\ntitle: 空\n---\n");
    assert_eq!(out, "---\ntitle: 空\n---\n");
    // 完全な空ファイルは空のまま
    assert_eq!(format_str(""), "");
}

/// CRLF の本文は CRLF のまま整形する（Phase 87 までは LF に変えていた。Windows の git が CRLF で
/// 取り出す原稿で、改行コードだけが違う整形差分が全ファイルに出ていた）
#[test]
fn crlf_の本文は_crlf_のまま整形する() {
    let out = format_str("# 見出し\r\n\r\n一行目\r\n二行目\r\n");
    assert_eq!(out, "# 見出し\r\n\r\n一行目\r\n二行目\r\n");
    let out = format_str("見出し\r\n===\r\n");
    assert_eq!(out, "# 見出し\r\n");
}

/// Phase 7 記法（Admonition・脚注）のサンプル。
/// 脚注定義を本文の途中に置き、未参照の定義も混ぜてある
const PHASE7_SAMPLE: &str = r#"---
title: 執筆表現
---

# 執筆表現

> [!note]
> 小文字で書いた種別

> [!WARNING] 独自タイトル
> 本文

先頭の参照[^used]。

[^used]: 使われる脚注

途中の段落。

[^unused]: 参照されない脚注
"#;

#[test]
fn admonition_は大文字正規化されタイトルを温存する() {
    let out = format_str(PHASE7_SAMPLE);
    assert!(out.contains("> [!NOTE]\n"), "out:\n{out}");
    assert!(out.contains("> [!WARNING] 独自タイトル"), "out:\n{out}");
}

#[test]
fn 脚注定義は位置と未参照を温存する() {
    let out = format_str(PHASE7_SAMPLE);
    // 定義が文書末尾へ移動させられない（「途中の段落」より前に留まる）
    let def = out.find("[^used]:").expect("定義が残る");
    let para = out.find("途中の段落").expect("段落が残る");
    assert!(def < para, "定義が末尾へ移動している:\n{out}");
    // 未参照の定義も削除されない
    assert!(out.contains("[^unused]:"), "out:\n{out}");
}

#[test]
fn phase7_記法でも整形は冪等() {
    let once = format_str(PHASE7_SAMPLE);
    let twice = format_str(&once);
    assert_eq!(once, twice, "format(format(x)) == format(x)");
}

/// Phase 8 記法（数式）。$ 区切りの温存・通貨表記の不干渉を固定する
const MATH_SAMPLE: &str = r#"---
title: 数式
---

# 数式

インライン $x^2 + y^2$ とコード数式 $`a+b`$ を含む段落。

$$
\int_0^1 f(x) \, dx
$$

コーヒーは $5、ランチは $12 かかる。
"#;

#[test]
fn 数式の_dollar_区切りは温存される() {
    let out = format_str(MATH_SAMPLE);
    assert!(out.contains("$x^2 + y^2$"), "out:\n{out}");
    assert!(out.contains("$`a+b`$"), "out:\n{out}");
    // ブロック数式は改行を保つ（comrak 1.3.0 の整形は 1 行にまとめた）
    assert!(out.contains("$$\n\\int_0^1 f(x) \\, dx\n$$"), "out:\n{out}");
    // 通貨表記は数式にならない。comrak 1.2 以降の整形は数式が有効だと文中の `$` をすべて `\$` にする
    // （v0.23 Phase 111。0.59 まではエスケープしなかった）
    assert!(
        out.contains("コーヒーは \\$5、ランチは \\$12"),
        "out:\n{out}"
    );
}

/// 日本語の約物に隣接した強調（cjk_friendly_emphasis）を整形が書いたまま残す。comrak 1.4.0 の整形は
/// 強調の前後の文字を数値文字参照（`&#12399;`）に変えて、この原稿を壊した（v0.23 Phase 111 で 1.2.0 に止めた理由の 1 つ）
#[test]
fn 日本語の約物に隣接した強調は整形で変わらない() {
    let body = "# 強調\n\n\
                これは**「重要」**です。\n\n\
                **この文は重要です。**但し例外もあります。\n\n\
                これは*「強調」*です。\n\n\
                これは~~「取消」~~です。\n\n\
                [リンク](a.md)**強調**です。\n\n\
                **「重要」**[リンク](a.md)です。\n\n\
                日本語**English**日本語。\n\n\
                「**引用**」です。\n";
    let src = format!("---\ntitle: 強調\n---\n\n{body}");
    assert_kept(&src);
}

#[test]
fn 数式でも整形は冪等() {
    let once = format_str(MATH_SAMPLE);
    let twice = format_str(&once);
    assert_eq!(once, twice, "format(format(x)) == format(x)");
}

/// comrak 1.3.0 の整形で壊れた書き方を、整形が書いたまま残す（PR #134 のレビュー指摘。v0.23 Phase 111 で
/// comrak を 1.2.0 に止めた理由）。1.3.0 は脚注のラベルの `$` を整形のたびにエスケープし直し（`[^$100]` →
/// `[^\$100]` → `[^\\\$100]`）、複数行のインライン数式を 1 行にし（TeX の `%` のコメントが次の行まで
/// 取り込んで意味が変わる）、情報文字列の `&` を `&amp;` にした
#[test]
fn 脚注のラベル_複数行の数式_情報文字列は整形で変わらない() {
    let body = "# t\n\n\
                価格[^$100]。\n\n\
                式 $x % comment\n+y$ の段落。\n\n\
                $$x + y\n$$\n\n\
                ```rust title=\"A & B\"\nfn a() {}\n```\n\n\
                [^$100]:\n    説明\n";
    let src = format!("---\ntitle: t\n---\n\n{body}");
    assert_kept(&src);
}

/// comrak 1.2 の整形が 1 回で正規形にならない原稿でも、`setoka fmt` の結果は 1 回で安定する（PR #134 の
/// レビュー指摘。`format_document` が変わらなくなるまで整形し直す）。空行の無い定義リストの説明に箇条書きが
/// 続く原稿は、1 回目で説明の後ろに、2 回目で用語の後ろに空行が入っていた（箇条書きは説明の中に残る）。
/// 数式の直後の数字の文字参照は、1 回目で `$x$2`、2 回目で `\$x\$2` になっていた（0.59 から 1 回目で
/// 数式でなくなる。comrak の整形の挙動）
#[test]
fn 一度の整形で安定しない原稿も_fmt_の結果は冪等() {
    for body in ["料金\n: 基本料金\n  - 月額\n  - 年額\n", "$x$&#50;\n"] {
        let src = format!("---\ntitle: t\n---\n\n# t\n\n{body}");
        let once = format_str(&src);
        assert_eq!(format_str(&once), once, "format(format(x)) == format(x)");
    }
    let out = format_str("# t\n\n料金\n: 基本料金\n  - 月額\n  - 年額\n");
    assert!(out.contains("料金\n\n: 基本料金\n"), "out:\n{out}");
    assert!(
        out.contains("\n  - 月額\n  - 年額\n"),
        "箇条書きは説明の中に残る:\n{out}"
    );
}

/// 整形を繰り返しても変わり続ける原稿は整形しない（原稿のまま返す。PR #134 の 3 回目のレビュー指摘）。
/// 情報文字列の文字参照は 1 回の整形ごとに 1 段ずつ外れる（0.59 から）ので、重なった `&amp;amp;…` は上限の
/// 回数では変わらなくならない。上限で止めた結果を書くと `fmt` の直後の `fmt --check` が差分を出していた
#[test]
fn 整形を繰り返しても変わり続ける原稿は原稿のまま返す() {
    let src = "---\ntitle: t\n---\n\n# t\n\n\
               ```rust title=\"A &amp;amp;amp;amp;amp; B\"\nfn main() {}\n```\n";
    assert_eq!(format_str(src), src);
}

#[test]
fn math_無効なら_dollar_はテキストのまま() {
    let opts = MarkdownOptions {
        math: false,
        ..MarkdownOptions::default()
    };
    let out = format_document(
        &page_from("# t\n\n式 $x^2$ と $5 の話。\n"),
        &opts,
        &setoka_core::LintOptions::default(),
    )
    .unwrap();
    assert!(out.contains("式 $x^2$ と $5 の話。"), "out:\n{out}");
}

#[test]
fn fmt_は_include_フェンスを温存し冪等() {
    // 断片インクルード（Phase 51）は fmt では展開しない。
    // 情報文字列（file= / lines=）はバイト等価で往復する（Phase 39 の契約）
    let src = "# t\n\n```include file=\"snippets/note.md\" lines=2-5\n```\n\n本文。\n";
    let once = format_str(src);
    assert_eq!(once, src, "1 バイトも変わらない");
    assert_eq!(format_str(&once), once, "冪等");
}

#[test]
fn 定義リストと約物強調は_fmt_を往復しても壊れない() {
    // Phase 53 で有効化した 2 フラグ（description_lists / cjk_friendly_emphasis）は
    // comrak_options 経由で fmt / normalize / linkcheck にも効く。
    // 「整形すると記法が別物になる」ことが無いのを冪等性で縛る
    let source = concat!(
        "# 見出し\n",
        "\n",
        "これは**「重要」**です。\n",
        "\n",
        "SSG\n",
        "\n",
        ": 静的サイトジェネレータ。\n",
    );
    let once = format_str(source);
    assert!(once.contains("**「重要」**"), "強調が壊れる:\n{once}");
    assert!(
        once.contains(": 静的サイトジェネレータ。"),
        "定義が壊れる:\n{once}"
    );
    assert_eq!(format_str(&once), once, "冪等でない:\n{once}");
}

#[test]
fn 抑制コメント直後の空行を落として密着形へ整形する() {
    // comrak は HtmlBlock の後に必ず空行を挿入するが、抑制コメントは
    // 対象行との密着形が正規形（restore_setoka_syntax が空行を落とす）
    let source = concat!(
        "# 見出し\n",
        "\n",
        "<!-- setoka-lint-disable-next-line term-variant -->\n",
        "サーバの説明。\n",
    );
    let out = format_str(source);
    assert!(
        out.contains("<!-- setoka-lint-disable-next-line term-variant -->\nサーバの説明。"),
        "密着形にならない:\n{out}"
    );
    // 空行入りで書いても密着形へ正規化される
    let spaced = concat!(
        "# 見出し\n",
        "\n",
        "<!-- setoka-lint-disable-next-line term-variant -->\n",
        "\n",
        "サーバの説明。\n",
    );
    assert_eq!(format_str(spaced), out, "空行入りは密着形へ寄る");
}

#[test]
fn 抑制コメントの整形は冪等() {
    let source = concat!(
        "# 見出し\n",
        "\n",
        "<!-- setoka-lint-disable-next-line term-variant katakana-choon -->\n",
        "サーバの説明。\n",
        "\n",
        "<!-- setoka-lint-disable-next-line halfwidth-kana -->\n",
        "<!-- setoka-lint-disable-next-line fullwidth-alphanumeric -->\n",
        "続き。\n",
    );
    let once = format_str(source);
    assert_eq!(format_str(&once), once, "冪等でない:\n{once}");
    assert!(
        once.contains(
            "<!-- setoka-lint-disable-next-line halfwidth-kana -->\n<!-- setoka-lint-disable-next-line fullwidth-alphanumeric -->\n続き。"
        ),
        "積んだコメントも密着形:\n{once}"
    );
}

#[test]
fn 引用ブロック内の抑制コメントも密着形を保つ() {
    let source = concat!(
        "# 見出し\n",
        "\n",
        "> <!-- setoka-lint-disable-next-line term-variant -->\n",
        "> サーバの説明。\n",
    );
    let once = format_str(source);
    assert!(
        once.contains("> <!-- setoka-lint-disable-next-line term-variant -->\n> サーバの説明。"),
        "引用内で密着形にならない:\n{once}"
    );
    assert_eq!(format_str(&once), once, "冪等でない:\n{once}");
}

#[test]
fn tight_リスト項目内の抑制コメントを壊さない() {
    // tight リスト内では comrak は空行を挿入しない（1 改行に縮む）ため、
    // 復元条件が成立せず何もしないのが正
    let source = concat!(
        "# 見出し\n",
        "\n",
        "- 項目\n",
        "  <!-- setoka-lint-disable-next-line term-variant -->\n",
        "  サーバの説明。\n",
    );
    let once = format_str(source);
    assert!(
        once.contains(
            "- 項目\n  <!-- setoka-lint-disable-next-line term-variant -->\n  サーバの説明。"
        ),
        "リスト内の密着形が崩れた:\n{once}"
    );
    assert_eq!(format_str(&once), once, "冪等でない:\n{once}");
}

#[test]
fn 引用内の順序付きリストの桁上がりでもパニックせず原文のまま返す() {
    // comrak 0.53/0.54 の既知バグ: 入れ子内の順序付きリストが 9 → 10 項目で
    // 桁が増えると prefix 計算がずれて format_commonmark がパニックする。
    // setoka 側で捕捉し、該当ページは整形スキップ（原文のまま = fmt 差分なし）
    let src = concat!(
        "---\ntitle: t\n---\n\n# t\n\n",
        "> 1. a\n> 2. b\n> 3. c\n> 4. d\n> 5. e\n",
        "> 6. f\n> 7. g\n> 8. h\n> 9. i\n> 10. j\n",
    );
    let out = format_str(src);
    assert_eq!(out, src, "原文のまま（整形スキップ）");
}

#[test]
fn setoka_lint_以外の_html_コメントは空行付きのまま温存する() {
    let source = concat!(
        "# 見出し\n",
        "\n",
        "<!-- ただのメモ -->\n",
        "\n",
        "本文。\n",
    );
    let out = format_str(source);
    assert!(
        out.contains("<!-- ただのメモ -->\n\n本文。"),
        "普通のコメントの空行が消えた:\n{out}"
    );
    assert_eq!(format_str(&out), out, "冪等でない:\n{out}");
}

/// Windows の git が既定（core.autocrlf=true）で CRLF にして取り出した原稿は、改行コードだけの
/// 違いでは整形差分にならない。整形した結果も原稿の改行コード（CRLF）で返る（Phase 87）
#[test]
fn crlf_の原稿は改行コードを保って整形し改行だけの違いは差分にしない() {
    use setoka_core::{LineEnding, same_ignoring_line_endings};

    // 正規形の原稿を CRLF にしたもの: 整形しても同じバイト列
    let formatted_lf = format_str(SAMPLE);
    let formatted_crlf = formatted_lf.replace('\n', "\r\n");
    assert_eq!(LineEnding::of(&formatted_crlf), LineEnding::Crlf);
    assert_eq!(format_str(&formatted_crlf), formatted_crlf);

    // 整形が要る CRLF の原稿: 結果はすべて CRLF（LF だけの改行が残らない）で、frontmatter は
    // CRLF のままバイト温存。LF の原稿を整形した結果とは改行コードだけが違う
    let source_crlf = SAMPLE.replace('\n', "\r\n");
    let out = format_str(&source_crlf);
    assert!(
        !out.replace("\r\n", "").contains('\n'),
        "LF が残った: {out:?}"
    );
    assert!(
        out.starts_with("---\r\n# コメント行も温存される\r\ntitle: \"引用符 付きタイトル\"\r\n"),
        "{out:?}"
    );
    assert_eq!(out, formatted_crlf);
    assert!(
        !same_ignoring_line_endings(&out, &source_crlf),
        "整形差分はある"
    );
    // 冪等
    assert_eq!(format_str(&out), out);

    // CRLF と LF が混ざった正規形の原稿: 改行コードだけの違いなので差分にしない
    let mixed = formatted_lf.replacen('\n', "\r\n", 2);
    assert!(same_ignoring_line_endings(&format_str(&mixed), &mixed));
}

/// frontmatter は改行コードも含めてバイト温存する。LF と CRLF が混ざった frontmatter を原稿の
/// 改行コード（最初の改行）へそろえない。そろえるのは frontmatter の後ろ（本文）だけ
/// （PR #54 のレビュー指摘。整形が要る本文があると属性行の CRLF が LF に変わっていた）
#[test]
fn 改行コードが混ざった_frontmatter_もバイト温存する() {
    // 先頭の区切りが LF（= 原稿は LF）で、属性行の一部が CRLF
    let out = format_str("---\ntitle: a\r\norder: 2\n---\n\n見出し\n===\n");
    assert_eq!(out, "---\ntitle: a\r\norder: 2\n---\n\n# 見出し\n");
    assert_eq!(format_str(&out), out, "冪等");

    // 先頭の区切りが CRLF（= 原稿は CRLF）で、属性行の一部が LF。閉じの区切りの後ろが CRLF
    let out = format_str("---\r\ntitle: a\norder: 2\r\n---\r\n\r\n見出し\r\n===\r\n");
    assert_eq!(out, "---\r\ntitle: a\norder: 2\r\n---\r\n\r\n# 見出し\r\n");
    assert_eq!(format_str(&out), out, "冪等");

    // 本文が無い・BOM 付き・CR が続く（`\r\r\n`）原稿でも frontmatter の範囲を取り違えない
    assert_eq!(
        format_str("---\ntitle: a\r\n---\n"),
        "---\ntitle: a\r\n---\n"
    );
    let out = format_str("\u{feff}---\ntitle: a\r\norder: 2\n---\n\n見出し\n===\n");
    assert!(
        out.ends_with("---\ntitle: a\r\norder: 2\n---\n\n# 見出し\n"),
        "{out:?}"
    );
    assert_eq!(
        format_str("---\ntitle: a\r\r\nb: 1\n---\n\n見出し\n===\n"),
        "---\ntitle: a\r\r\nb: 1\n---\n\n# 見出し\n"
    );
}

#[test]
fn 改行コードは最初の改行で決める() {
    use setoka_core::LineEnding;
    assert_eq!(LineEnding::of("a\r\nb\n"), LineEnding::Crlf);
    assert_eq!(LineEnding::of("a\nb\r\n"), LineEnding::Lf);
    assert_eq!(LineEnding::of("改行なし"), LineEnding::Lf);
    assert_eq!(LineEnding::Crlf.apply("a\nb\n"), "a\r\nb\r\n");
}

/// comrak の整形が表示を変える原稿は、整形せずに原稿のまま返す（v0.24 Phase 120。`format_corpus` で見つけた例）
#[test]
fn 整形すると表示が変わる原稿は原稿のまま返す() {
    for body in [
        "A *注意***重要**の手順です。",
        "B _*重要*な点_ です。",
        "C ***重要*な点*です。",
        "E [https://example.com/a を見る",
        "F 詳細はhttps://example.com/?a=1&lt;b を見る。",
        "H 式 $x$&#50; です。",
        "K word**~、**です。",
    ] {
        // 整形できる所（`*` の箇条書き）が同じページにあっても、ページごと整形しない
        let src = format!("# t\n\n* 項目\n\n{body}\n");
        assert_eq!(format_str(&src), src);
    }
}

/// 末尾の空白を落とすとき、全角空白だけの段落まで落としていた（v0.24 Phase 120）
#[test]
fn 末尾の全角空白だけの段落を残す() {
    let src = "# t\n\n本文\n\n\u{3000}\n";
    assert_eq!(format_str(src), src);
}

/// 抑制コメントの後ろの空行を落とすと、項目の段落（`<p>`）が無くなる（v0.24 Phase 120）
#[test]
fn リストの中の抑制コメントは後ろの空行を保つ() {
    let src = "# t\n\n* <!-- setoka-lint-disable-next-line term-variant -->\n\n  サーバの説明。\n";
    let out = format_str(src);
    assert!(
        out.contains("term-variant -->\n  \n  サーバの説明。") && out.contains("\n- "),
        "out:\n{out}"
    );
    assert_eq!(format_str(&out), out, "冪等でない:\n{out}");
}

/// 整形で抑制コメントの対象が変わらない（v0.24 Phase 120。別のエージェントの確認で見つけた例）
#[test]
fn 抑制コメントの対象は整形で変わらない() {
    let x = "<!-- setoka-lint-disable-next-line fullwidth-alphanumeric -->";
    let suppressed = |source: &str| {
        let (opts, lint) = (
            MarkdownOptions::default(),
            setoka_core::LintOptions::default(),
        );
        let page = page_from(source);
        let diags = setoka_core::lint_page(&page, &opts, &lint).unwrap();
        let out = setoka_core::apply_suppressions(diags, std::slice::from_ref(&page), &opts, &lint);
        (out.suppressed, out.diags.len())
    };
    for body in [
        format!("本文[^1]\n\n{x}\n[^1]: 単位は ＫＢ です。\n"),
        format!("- a\n  {x}\n\n* ＡＢＣ\n"),
        format!("{x}\n[^1] ＡＢＣ は [注]:\nＸＹＺ\n\n[^1]: x\n"),
        format!("{x}\n[r]: a.md\nＡＢＣ です。\n"),
        format!("{x}\n-\n  ＡＢＣ\n"),
    ] {
        let src = format!("# t\n\n{body}");
        assert_eq!(suppressed(&format_str(&src)), suppressed(&src), "{src}");
    }
}

/// 抑制コメントの対象に飛ばす行は、構文木で見分ける（PR #163 のレビュー指摘）
#[test]
fn 脚注や区切りに見えるだけの行は抑制の対象になる() {
    let lint = setoka_core::LintOptions::default();
    let x = "<!-- setoka-lint-disable-next-line fullwidth-alphanumeric -->";
    let left = |source: &str, opts: &MarkdownOptions| -> Vec<usize> {
        let page = page_from(source);
        let diags = setoka_core::lint_page(&page, opts, &lint).unwrap();
        setoka_core::apply_suppressions(diags, std::slice::from_ref(&page), opts, &lint)
            .diags
            .iter()
            .filter(|d| d.rule.id == "fullwidth-alphanumeric")
            .filter_map(|d| d.span.map(|s| s.start_line))
            .collect()
    };
    let no_gfm = MarkdownOptions {
        gfm: false,
        ..MarkdownOptions::default()
    };
    assert_eq!(
        left(&format!("{x}\n[^Ａ]:\n\nＢは次段落です。\n"), &no_gfm),
        [4]
    );
    for code in ["[^1]:", "<!-- end list -->"] {
        let src = format!("{x}\n\n    {code}\n\nＢは次段落です。\n");
        assert_eq!(left(&src, &MarkdownOptions::default()), [5], "{src}");
    }
}

/// 参照されていない脚注は表示されないが、整形は中身を書き直す（PR #163 のレビュー指摘）
#[test]
fn 参照されていない脚注の中も確かめる() {
    for note in [
        "[^1]:\n    | 式 | 説明 |\n    |---|---|\n    | a|b | 論理和 |\n",
        "[^1]: *注意***重要**の手順\n",
        "> [^1]: *注意***重要**の手順\n",
        "[^1]: &#xFF21; です。\n",
    ] {
        let src = format!("# 題\n\n* 項目\n\n{note}");
        assert_eq!(format_str(&src), src);
    }
}

/// 文字参照が文字に戻ると、表記ゆれの検査の対象になる（PR #163 のレビュー指摘）
#[test]
fn 表記ゆれの検査の対象が変わる文字参照は整形しない() {
    for text in [
        "&#xFF21; です。",
        "&#xFF76;ナ",
        "サ&#12540;バー",
        "A&#xFF61;B",
        "A&#xFF62;B",
        "A&#xFF63;B",
        "A&#xFF64;B",
        "A&#xFF65;B",
    ] {
        let src = format!("# 題\n\n* 項目\n\n{text}\n");
        assert_eq!(format_str(&src), src);
    }
    for text in [
        "&#50;月",
        "C&#43;&#43;",
        "&copy; 2026",
        "A&mdash;B",
        "caf&eacute;",
        "&lt;b&gt; &amp; c",
        "www.example.com/ＡＢＣ",
        "[a@example.com](mailto:a@example.com)",
        "[tel:０９０](tel:０９０)",
    ] {
        let out = format_str(&format!("# 題\n\n* 項目\n\n{text}\n"));
        assert!(out.contains("- 項目"), "{text}");
    }
}

#[test]
fn 列の数を超えたセルがある表は整形しない() {
    let head = "| 式 | 説明 |\n|---|---|\n";
    let src = format!("# t\n\n{head}| a|b | 論理和 |\n");
    assert_eq!(format_str(&src), src);
    // 足りないセル・空のセル・エスケープした `|` は整形する
    for row in [
        "| a |",
        "| a | |",
        "| a | b",
        "a | b",
        "| a\\|b | c |",
        "| a | b | |",
    ] {
        let src = format!("# t\n\n{head}{row}\n");
        assert!(format_str(&src).contains("| --- | --- |"), "{row}");
    }
}

#[test]
fn 空のチェック項目の後ろに文が続いても整形する() {
    let src = "# t\n\n* [ ]\n* [x]\n\n本文\n";
    let out = format_str(src);
    assert_eq!(out, "# t\n\n- [ ] \n- [x] \n\n本文\n");
    assert_eq!(format_str(&out), out);
    for (body, want) in [
        ("* [X]\n\n2026年の話\n", "- [X] \n\n2026年の話\n"),
        ("* [ ]\n\n1.5 倍\n", "- [ ] \n\n1.5 倍\n"),
        ("* [ ]\n\n\u{3000}本文\n", "- [ ] \n\n\u{3000}本文\n"),
        ("> * [ ]\n>\n> 本文\n", "> - [ ] \n>\n> 本文\n"),
        (
            "> [!NOTE]\n> * [ ]\n>\n> 本文\n",
            "> [!NOTE]\n> - [ ] \n>\n> 本文\n",
        ),
        ("* a\n  * [ ]\n\n本文\n", "- a\n  - [ ] \n\n本文\n"),
        ("1. [ ]\n2. b\n", "1. [ ] \n2. b\n"),
    ] {
        let out = format_str(body);
        assert_eq!(out, want);
        assert_eq!(format_str(&out), out);
    }
    // 整形した後のリストの区切りの後ろでも、抑制が続く
    let x = "<!-- setoka-lint-disable-next-line fullwidth-alphanumeric -->";
    let out = format_str(&format!("* a\n  {x}\n\n+ ＡＢＣ\n"));
    assert_eq!(
        out,
        format!("- a\n  {x}\n\n<!-- end list -->\n\n- ＡＢＣ\n")
    );
}

#[test]
fn コードブロックの中は記法の復元をしない() {
    let code = "```markdown\n<!-- setoka-lint-disable-next-line term-variant -->\n\n本文\n\n> [!NOTE] - 題\n\n図: x {\\#fig:x}\n```\n";
    assert_eq!(
        format_str(&format!("# t\n\n1) a\n\n文\n\n* * *\n\n{code}")),
        format!("# t\n\n1) a\n\n文\n\n-----\n\n{code}")
    );
}

#[test]
fn 定義リストの説明の外の段落が変わる原稿は整形しない() {
    let src = "- 本文\n      <div>\n  \n  用語\n  : 説明\n";
    assert_eq!(format_str(src), src);
}

/// 用語辞書の検査の結果も変えない。記号入りの語でも、辞書に無ければ整形する（PR #163 のレビュー指摘）
#[test]
fn 用語辞書の検査の結果が変わる文字参照は整形しない() {
    let lint = setoka_core::LintOptions {
        terms: [("Cpp".to_string(), vec!["C++".to_string()])].into(),
        ..Default::default()
    };
    let format =
        |src: &str| format_document(&page_from(src), &MarkdownOptions::default(), &lint).unwrap();
    let src = "* C&#43;&#43;\n";
    assert_eq!(format(src), src);
    assert_eq!(format("* C&#43;\n"), "- C+\n");
}

/// 警告の数と表記が同じでも、抑制する行や置き換えの候補が変わるなら整形しない（PR #163 のレビュー指摘）
#[test]
fn 警告の行や候補が変わる文字参照は整形しない() {
    let term = |to: &str, from: &str| (to.to_string(), vec![from.to_string()]);
    let lint = setoka_core::LintOptions {
        terms: [
            term("Node.js", "Node"),
            term("GitHub", "Hub"),
            term("HubSpot", "Hub"),
        ]
        .into(),
        ..Default::default()
    };
    let x = "<!-- setoka-lint-disable-next-line term-variant -->";
    for body in [
        format!("{x}\nNode&#46;js\n&#78;ode\n"),
        format!("{x}\nNode&#46;js です\n\n> &#78;ode\n"),
        "GitHub&#83;pot &#72;ubSpot\n".to_string(),
    ] {
        let src = format!("# 題\n\n* 項目\n\n{body}");
        let out = format_document(&page_from(&src), &MarkdownOptions::default(), &lint).unwrap();
        assert_eq!(out, src);
    }
    // 変わらなければ整形する
    let src = format!("# 題\n\n* 項目\n\n{x}\nNode &copy;\n");
    let out = format_document(&page_from(&src), &MarkdownOptions::default(), &lint).unwrap();
    assert!(out.contains("- 項目"), "{out}");
}
