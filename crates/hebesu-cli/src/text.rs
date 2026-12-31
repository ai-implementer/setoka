//! 検査する文章を、原文の範囲で取り出す

use std::ops::Range;

use comrak::nodes::{AstNode, NodeValue, Sourcepos};
use comrak::{Arena, Options, parse_document};

/// Markdown の中の文章の、原文での範囲（文書の順）。
///
/// コードブロック・インラインコード・HTML・数式・frontmatter・URL（自動リンクの文言を含む）・文字参照（`&amp;`）・
/// ラベル（`{#fig:x}`）は含まない。参照の無い脚注の定義も、描画されないので含まない。見出し・表・リンクの文言・
/// 強調の中は含む。
///
/// setoka-core の `extract_text_spans` と同じ規則にする（comrak の版と拡張もそろえる）。`tests/markdown/` の例を
/// 両方のテストが読む
pub fn markdown_ranges(source: &str) -> Vec<Range<usize>> {
    let arena = Arena::new();
    let root = parse_document(&arena, source, &options());
    let lines = line_starts(source);
    let mut out = Vec::new();
    for node in root.descendants() {
        let data = node.data.borrow();
        if let NodeValue::Text(text) = &data.value
            && let Some(range) = text_range(text, &data.sourcepos, source, &lines)
            && !in_autolink(node, source, &lines)
        {
            let start = range.start;
            out.extend(prose(&source[range]).map(|r| start + r.start..start + r.end));
        }
    }
    out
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

/// 原稿の構造（文章の中身を除いたもの）。自動修正の前後で比べ、違えばその修正を当てない。
///
/// 全角を半角にすると、強調が消える（`**100%**ＡＢＣ`）・リストやリンクや HTML のタグになる（`１. 概要`・`[Ａ]`・
/// `<Ｔ>`）・リンクの定義との対応が切れる（`[ＡＢＣ]`）など、書き方ごとに違う壊れ方をする。書き方を 1 つずつ
/// 除くと漏れるので、直した結果を解析して確かめる（PR #161 のレビュー指摘）
pub fn structure(source: &str) -> String {
    let arena = Arena::new();
    let root = parse_document(&arena, source, &options());
    let lines = line_starts(source);
    let mut out = String::new();
    let mut in_text = false;
    // 文字参照とエスケープの数。`&ａｍｐ;` が文字参照になる・`\(` の `(` だけが置き換わる、を見つける
    let (mut references, mut escapes) = (0, 0);
    for node in root.descendants() {
        let data = node.data.borrow();
        let NodeValue::Text(text) = &data.value else {
            // Debug の文字列は、リンク先・コード・HTML・数式・リストの番号などの中身を含む
            out.push_str(&format!("{}{:?}\n", node.ancestors().count(), data.value));
            in_text = false;
            continue;
        };
        // 隣り合うテキストの分かれ方は見ない
        if !in_text {
            out.push_str("text\n");
            in_text = true;
        }
        if let Some(range) = text_range(text, &data.sourcepos, source, &lines) {
            let raw = &source[range];
            references += raw
                .match_indices('&')
                .filter(|&(i, _)| markup_len(&raw[i..]).is_some())
                .count();
            let mut chars = raw.chars().peekable();
            while let Some(c) = chars.next() {
                if c == '\\' && chars.next_if(char::is_ascii_punctuation).is_some() {
                    escapes += 1;
                }
            }
        }
    }
    out + &format!("{references} {escapes}")
}

/// テキストノードの、原文での範囲。
///
/// ノードの文字列は、エスケープ（`\*`）や文字参照（`&amp;`）を戻した後のもので、原文と長さが違うことがある。
/// 位置と自動修正が狂わないよう、検査には原文の範囲をそのまま使う
fn text_range(text: &str, pos: &Sourcepos, source: &str, lines: &[usize]) -> Option<Range<usize>> {
    let range = byte_range(pos, lines)?;
    match source.get(range.clone()) {
        Some(raw) if raw == text || raw.contains(['\\', '&']) => Some(range),
        // comrak の位置が原文とずれている。その行の中で探し、見つからなければ検査しない
        // （違う場所を報告・修正するより、見逃すほうがよい）
        _ => {
            let line = lines[pos.start.line - 1];
            let end = lines.get(pos.start.line).copied().unwrap_or(source.len());
            let at = line + source[line..end].find(text)?;
            Some(at..at + text.len())
        }
    }
}

/// 自動リンク（`<https://…>`・`<tel:…>`・裸の URL）の文言か。文言が URL そのものなので検査しない
fn in_autolink<'a>(node: &'a AstNode<'a>, source: &str, lines: &[usize]) -> bool {
    node.ancestors().skip(1).any(|link| {
        let data = link.data.borrow();
        matches!(data.value, NodeValue::Link(_))
            && byte_range(&data.sourcepos, lines)
                .and_then(|r| source.get(r))
                .is_none_or(|raw| !raw.starts_with('['))
    })
}

fn byte_range(pos: &Sourcepos, lines: &[usize]) -> Option<Range<usize>> {
    let start = lines.get(pos.start.line.checked_sub(1)?)? + pos.start.column.checked_sub(1)?;
    let end = lines.get(pos.end.line.checked_sub(1)?)? + pos.end.column;
    (start <= end).then_some(start..end)
}

/// 原文から、文字参照（`&amp;`・`&#12469;`）・ラベル（`{#fig:x}`）・URL（`file:///…` など）を除いた範囲
pub fn prose(raw: &str) -> impl Iterator<Item = Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while let Some(at) = raw[i..].find(['&', '{', ':']) {
        let at = i + at;
        let skip = match raw[at..].starts_with(':') {
            true => url_range(raw, start, at),
            false => markup_len(&raw[at..]).map(|len| at..at + len),
        };
        if let Some(skip) = skip {
            out.push(start..skip.start);
            start = skip.end;
            i = start;
        } else {
            i = at + 1;
        }
    }
    out.push(start..raw.len());
    out.into_iter().filter(|r| !r.is_empty())
}

/// `raw` の `colon` の位置が `scheme://…` の `:` なら、URL の範囲（`from` より前は見ない）。
/// 空白・括弧・句読点で終わりとみなす
fn url_range(raw: &str, from: usize, colon: usize) -> Option<Range<usize>> {
    let rest = raw[colon..].strip_prefix("://")?;
    let scheme = raw[from..colon]
        .bytes()
        .rev()
        .take_while(|b| b.is_ascii_alphanumeric() || b"+-.".contains(b))
        .count();
    let end = rest
        .find(|c: char| c.is_whitespace() || "<>\"「」『』（）、。".contains(c))
        .unwrap_or(rest.len());
    (scheme > 0 && end > 0).then_some(colon - scheme..raw.len() - rest.len() + end)
}

/// `text` の先頭が文字参照かラベルなら、その長さ
fn markup_len(text: &str) -> Option<usize> {
    if let Some(rest) = text.strip_prefix('&') {
        let name = &rest[..rest.find(';')?];
        let digits = |s: &str, max: usize, radix: u32| {
            (1..=max).contains(&s.len()) && s.chars().all(|c| c.is_digit(radix))
        };
        let valid = match name.strip_prefix('#') {
            Some(n) => match n.strip_prefix(['x', 'X']) {
                Some(hex) => digits(hex, 6, 16),
                None => digits(n, 7, 10),
            },
            None => !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric()),
        };
        return valid.then_some(name.len() + 2);
    }
    // `setoka fmt` などが `{\#fig:x}` と書くことがある
    let rest = text
        .strip_prefix("{#")
        .or_else(|| text.strip_prefix("{\\#"))?;
    let label = &rest[..rest.find('}')?];
    (!label.is_empty() && !label.contains(char::is_whitespace))
        .then_some(text.len() - rest.len() + label.len() + 1)
}

/// 各行の先頭のバイト位置（comrak と同じく LF・CRLF・CR を行の終わりとする）
pub fn line_starts(source: &str) -> Vec<usize> {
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
        // エスケープ・文字参照・CRLF・CR・引用・リスト・BOM の後ろでも、範囲は原文の文字を指す
        for source in [
            "a \\* b &amp; ｻｰﾊﾞ です\n",
            "一行目\r\n二行目 ｻｰﾊﾞ\r\n",
            "一行目\r&amp; ｻｰﾊﾞ\n三行目 ｻｰﾊﾞ\n",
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
