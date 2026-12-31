//! 検査する文章を、原文の範囲で取り出す

use std::ops::Range;

use comrak::nodes::{AstNode, NodeValue};
use comrak::{Arena, Options, parse_document};

/// Markdown の中の文章の範囲（文書の順）。
///
/// コードブロック・インラインコード・HTML・数式・frontmatter・リンクの URL は含まない。参照の無い脚注の定義も、
/// 描画されないので含まない。見出し・表・リンクの
/// 文言・強調の中は含む。読み方は setoka の `setoka lint` と同じ（comrak の版と拡張をそろえている）
pub fn markdown_ranges(source: &str) -> Vec<Range<usize>> {
    let arena = Arena::new();
    let root = parse_document(&arena, source, &options());
    let lines = line_starts(source);
    root.descendants()
        .filter_map(|node| text_range(node, source, &lines))
        .collect()
}

fn options() -> Options<'static> {
    let mut o = Options::default();
    o.extension.table = true;
    o.extension.strikethrough = true;
    o.extension.autolink = true;
    o.extension.tasklist = true;
    o.extension.alerts = true;
    o.extension.footnotes = true;
    o.extension.math_dollars = true;
    o.extension.math_code = true;
    o.extension.front_matter_delimiter = Some("---".to_string());
    o.extension.cjk_friendly_emphasis = true;
    o.extension.description_lists = true;
    o
}

/// テキストノードの、原文での範囲。
///
/// ノードの文字列は、エスケープ（`\*`）や文字参照（`&amp;`）を戻した後のもので、原文と長さが違うことがある。
/// 位置と自動修正が狂わないよう、検査には原文の範囲をそのまま使う
fn text_range<'a>(node: &'a AstNode<'a>, source: &str, lines: &[usize]) -> Option<Range<usize>> {
    let data = node.data.borrow();
    let NodeValue::Text(text) = &data.value else {
        return None;
    };
    // `<https://…>` や裸の URL の文言は URL そのもの
    if let Some(parent) = node.parent()
        && let NodeValue::Link(link) = &parent.data.borrow().value
        && link.url.ends_with(text.as_ref())
        && (text.contains("://") || text.starts_with("www.") || text.contains('@'))
    {
        return None;
    }
    let pos = data.sourcepos;
    let start = lines.get(pos.start.line.checked_sub(1)?)? + pos.start.column.checked_sub(1)?;
    let end = lines.get(pos.end.line.checked_sub(1)?)? + pos.end.column;
    let raw = source.get(start..end);
    match raw {
        Some(raw) if raw == text.as_ref() || raw.contains(['\\', '&']) => Some(start..end),
        // comrak の位置が原文とずれている。その行の中で探し、見つからなければ検査しない
        // （違う場所を報告・修正するより、見逃すほうがよい）
        _ => {
            let line = lines[pos.start.line - 1];
            let rest = source[line..].split('\n').next()?;
            rest.find(text.as_ref())
                .map(|i| line + i..line + i + text.len())
        }
    }
}

/// 各行の先頭のバイト位置（comrak と同じく LF・CRLF・CR を行の終わりとする）
fn line_starts(source: &str) -> Vec<usize> {
    let bytes = source.as_bytes();
    let ends = bytes
        .iter()
        .enumerate()
        .filter(|&(i, &b)| b == b'\n' || (b == b'\r' && bytes.get(i + 1) != Some(&b'\n')));
    std::iter::once(0).chain(ends.map(|(i, _)| i + 1)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(source: &str) -> Vec<&str> {
        markdown_ranges(source)
            .into_iter()
            .map(|r| &source[r])
            .collect()
    }

    #[test]
    fn コードと_url_と_frontmatter_を除く() {
        let source = "---\ntitle: 題\n---\n\n# 見出し\n\n本文 `コード` と [文言](https://example.com/パス)。\n\n```\nブロック\n```\n\n<b>強い</b> $x$ <https://example.com/サーバ>\n\n| 列 | B |\n| --- | --- |\n| **値** | y |\n";
        let got = texts(source).concat();
        for kept in ["見出し", "本文", "文言", "強い", "列", "値"] {
            assert!(got.contains(kept), "{kept}: {got}");
        }
        for dropped in ["題", "コード", "パス", "ブロック", "サーバ"] {
            assert!(!got.contains(dropped), "{dropped}: {got}");
        }
    }

    #[test]
    fn 原文の位置を返す() {
        // エスケープ・文字参照・CRLF・引用・リスト・BOM の後ろでも、範囲は原文の文字を指す
        for source in [
            "a \\* b &amp; ｻｰﾊﾞ です\n",
            "一行目\r\n二行目 ｻｰﾊﾞ\r\n",
            "> - 引用 ｻｰﾊﾞ\n>   続き ｻｰﾊﾞ\n",
            "\u{feff}先頭 ｻｰﾊﾞ\n",
            "| a | ｻｰﾊﾞ |\n| --- | --- |\n| x \\| y | ｻｰﾊﾞ |\n",
            "本文[^a]\n\n[^a]: 脚注 ｻｰﾊﾞ\n",
            "\t1. x\n\n1.\tタブ ｻｰﾊﾞ\n",
        ] {
            let found: usize = texts(source).iter().map(|t| t.matches("ｻｰﾊﾞ").count()).sum();
            assert_eq!(
                found,
                source.matches("ｻｰﾊﾞ").count(),
                "{source:?}: {:?}",
                texts(source)
            );
        }
    }
}
