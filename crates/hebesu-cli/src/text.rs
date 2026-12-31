//! 検査する文章を、原文の範囲で取り出す

use std::collections::BTreeMap;
use std::ops::Range;
use std::path::Path;

use comrak::nodes::{AstNode, NodeValue, Sourcepos};
use comrak::{Anchorizer, Arena, Options, parse_document};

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
    let urls = url_ranges(source, &decorated(root, source, &lines));
    let mut out = Vec::new();
    for node in root.descendants() {
        let data = node.data.borrow();
        if let NodeValue::Text(text) = &data.value
            && let Some(range) = text_range(text, &data.sourcepos, source, &lines)
            && !in_autolink(node, source, &lines)
        {
            out.extend(prose(source, range, &urls));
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

/// 原稿の構造と、その中の文章。自動修正の前後で比べ、違えばその修正を当てない。
///
/// 全角を半角にすると、強調が消える（`**100%**ＡＢＣ`）・リストやリンクや HTML のタグになる（`１. 概要`・`[Ａ]`・
/// `<Ｔ>`）・リンクの定義との対応が切れる（`[ＡＢＣ]`）など、書き方ごとに違う壊れ方をする。書き方を 1 つずつ
/// 除くと漏れるので、直した結果を解析して確かめる。文章の中身も比べるのは、リンクや強調の数が同じまま別の文字へ移る
/// （`[Ａ] と [Ｂ]` で、リンクが前から後ろへ移る）ことがあるため（PR #161 のレビュー指摘）
pub struct Outline {
    pieces: Vec<Piece>,
}

enum Piece {
    /// 構造（文章のほか）
    Fixed(String),
    /// 文章の、原文での範囲と中身
    Text(Range<usize>, String),
}

impl Outline {
    /// `edits`（文章に当てる予定の置き換え。後ろから順・重ならない）を当てた後の姿。直す前の原稿に予定の
    /// 置き換えを渡したものと、直した原稿に何も渡さないものが同じなら、構造は変わらず、文章も同じ場所にある
    pub fn with(&self, edits: &[(Range<usize>, &str)]) -> String {
        let mut out = String::new();
        for piece in &self.pieces {
            match piece {
                Piece::Fixed(s) => out.push_str(s),
                Piece::Text(range, raw) => {
                    let mut planned = raw.clone();
                    // 後ろから順なので、この範囲に入るものは続けて並んでいる
                    let first = edits.partition_point(|(r, _)| r.start >= range.end);
                    for (r, new) in edits[first..]
                        .iter()
                        .take_while(|(r, _)| r.start >= range.start)
                    {
                        planned.replace_range(r.start - range.start..r.end - range.start, new);
                    }
                    out.push_str(&planned);
                }
            }
        }
        out
    }

    /// `path` はファイルの場所（自分自身への `./a.md#見出し` を見分ける）
    pub fn new(source: &str, path: &Path) -> Self {
        let arena = Arena::new();
        let root = parse_document(&arena, source, &options());
        let lines = line_starts(source);
        let mut pieces = Vec::new();
        let mut in_text = false;
        // 文字参照とエスケープの数。`&ａｍｐ;` が文字参照になる・`\(` の `(` だけが置き換わる、を見つける
        let (mut references, mut escapes) = (0, 0);
        // 見出しのアンカーと、ページの中へのリンク。見出しを直すとアンカーが変わり、リンクが切れる
        let mut anchorizer = Anchorizer::new();
        let (mut anchors, mut fragments) = (Vec::new(), Vec::new());
        for node in root.descendants() {
            let data = node.data.borrow();
            let NodeValue::Text(text) = &data.value else {
                // Debug の文字列は、リンク先・コード・HTML・数式・リストの番号などの中身を含む
                pieces.push(Piece::Fixed(format!(
                    "\n{}{:?}\n",
                    node.ancestors().count(),
                    data.value
                )));
                match &data.value {
                    NodeValue::Heading(_) => {
                        anchors.push(anchorizer.anchorize(&heading_text(node)))
                    }
                    NodeValue::Link(link) => {
                        if let Some((to, fragment)) = link.url.split_once('#')
                            && is_self(to, path)
                        {
                            fragments.push(percent_decode(fragment));
                        }
                    }
                    _ => {}
                }
                in_text = false;
                continue;
            };
            // 隣り合うテキストの分かれ方は見ない（続けて書く）
            if !in_text {
                pieces.push(Piece::Fixed("text:".to_string()));
                in_text = true;
            }
            let Some(range) = text_range(text, &data.sourcepos, source, &lines) else {
                pieces.push(Piece::Fixed(text.to_string()));
                continue;
            };
            let raw = &source[range.clone()];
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
            pieces.push(Piece::Text(range, raw.to_string()));
        }
        let targets: Vec<Option<usize>> = fragments
            .iter()
            .map(|f| anchors.iter().position(|a| a == f))
            .collect();
        pieces.push(Piece::Fixed(format!("{references} {escapes} {targets:?}")));
        Self { pieces }
    }
}

/// 見出しの文章（アンカーのもと。comrak が見出しの id を作るときと同じく、コードと数式も含む）
fn heading_text<'a>(heading: &'a AstNode<'a>) -> String {
    let mut out = String::new();
    for node in heading.descendants() {
        match &node.data.borrow().value {
            NodeValue::Text(text) => out.push_str(text),
            NodeValue::Code(code) => out.push_str(&code.literal),
            NodeValue::Math(math) => out.push_str(&math.literal),
            NodeValue::LineBreak | NodeValue::SoftBreak => out.push(' '),
            _ => {}
        }
    }
    out
}

/// リンクの `#` より前（`to`）が、`path` のファイル自身を指すか。`?view=full` のようなクエリは見ない
fn is_self(to: &str, path: &Path) -> bool {
    let to = to.split('?').next().unwrap_or_default();
    if to.is_empty() {
        return true;
    }
    let mut resolved = path.parent().unwrap_or(Path::new("")).to_path_buf();
    for part in percent_decode(to).split('/') {
        match part {
            "" | "." => {}
            ".." => {
                resolved.pop();
            }
            name => resolved.push(name),
        }
    }
    !to.starts_with('/') && resolved == path
}

/// `%XX` を戻す（`#%E6%A6%82` のように書いたリンク）。UTF-8 にならなければ元のまま
fn percent_decode(text: &str) -> String {
    let mut out = Vec::new();
    let mut rest = text.as_bytes();
    while let Some((&b, tail)) = rest.split_first() {
        let hex = |b: Option<&u8>| b.and_then(|&b| (b as char).to_digit(16));
        if b == b'%'
            && let (Some(hi), Some(lo)) = (hex(tail.first()), hex(tail.get(1)))
        {
            out.push((hi * 16 + lo) as u8);
            rest = &tail[2..];
        } else {
            out.push(b);
            rest = tail;
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| text.to_string())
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

/// 自動リンク（`<https://…>`・`<tel:…>`・裸の URL）か、URL そのもの（`http://` か `mailto:` を除いたものも）を
/// 文言にしたリンクの文言か。検査しない
fn in_autolink<'a>(node: &'a AstNode<'a>, source: &str, lines: &[usize]) -> bool {
    node.ancestors().skip(1).any(|link| {
        let data = link.data.borrow();
        let NodeValue::Link(to) = &data.value else {
            return false;
        };
        // 整形は `www.e.com` を `[www.e.com](http://www.e.com)` に、`[a@e.com](mailto:a@e.com)` を `<a@e.com>` に変える
        let label = heading_text(link);
        ["http://", "mailto:"]
            .iter()
            .any(|scheme| to.url.strip_prefix(scheme) == Some(&label))
            || to.url == label && label.contains(':')
            || byte_range(&data.sourcepos, lines)
                .and_then(|r| source.get(r))
                .is_none_or(|raw| !raw.starts_with('['))
    })
}

fn byte_range(pos: &Sourcepos, lines: &[usize]) -> Option<Range<usize>> {
    let start = lines.get(pos.start.line.checked_sub(1)?)? + pos.start.column.checked_sub(1)?;
    let end = lines.get(pos.end.line.checked_sub(1)?)? + pos.end.column;
    (start <= end).then_some(start..end)
}

/// 原文の `range` から、文字参照（`&amp;`・`&#12469;`）・ラベル（`{#fig:x}`）・URL（`urls`）を除いた範囲
pub fn prose(source: &str, range: Range<usize>, urls: &[Range<usize>]) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start = range.start;
    let mut i = start;
    let mut urls = urls[urls.partition_point(|u| u.end <= range.start)..]
        .iter()
        .peekable();
    while i < range.end {
        let skip = if let Some(url) = urls.next_if(|u| u.start <= i) {
            i..url.end.min(range.end)
        } else {
            // 次の URL か記号まで進む
            let end = urls.peek().map_or(range.end, |u| u.start.min(range.end));
            match source[i..end].find(['&', '{']) {
                None => {
                    i = end;
                    continue;
                }
                Some(at) => match markup_len(&source[i + at..end]) {
                    Some(len) => i + at..i + at + len,
                    None => {
                        i += at + 1;
                        continue;
                    }
                },
            }
        };
        out.push(start..skip.start);
        start = skip.end;
        i = start;
    }
    out.push(start..range.end);
    out.retain(|r| !r.is_empty());
    out
}

/// `**`・`~~` で囲まれた中身の、原文での範囲（始まり → 終わり）。
///
/// 記号の並びではなく comrak の構文木で決める（`**対象**s3://bucket/**-Ａ.csv` の URL の前の `**` は、開きではなく閉じ。
/// PR #161 のレビュー指摘）。`**s3://bucket/**/Ａ.csv` や `**s3://bucket/**-Ａ.csv` のように、閉じの後ろへパスが続いて
/// 見えるものは除く（同じ行に `**` を含む URL がほかにもあると、対応がずれてこう読まれる）
fn decorated<'a>(root: &'a AstNode<'a>, source: &str, lines: &[usize]) -> BTreeMap<usize, usize> {
    let mut out = BTreeMap::new();
    for node in root.descendants() {
        let data = node.data.borrow();
        let mark = match data.value {
            NodeValue::Strong(_) => "**",
            NodeValue::Strikethrough(_) => "~~",
            _ => continue,
        };
        if let Some(range) = byte_range(&data.sourcepos, lines)
            && let Some(raw) = source.get(range.clone())
            && raw.len() >= mark.len() * 2
            && raw.starts_with(mark)
            && raw.ends_with(mark)
        {
            let inner = range.start + mark.len()..range.end - mark.len();
            let after = source[range.end..].chars().next();
            let in_path = after == Some('/')
                || source[inner.clone()].ends_with('/')
                    && after.is_some_and(|c| c.is_ascii_graphic());
            if !in_path {
                out.insert(inner.start, inner.end);
            }
        }
    }
    out
}

/// 原文の中の URL（`scheme://` から始まるもの）の範囲。
///
/// テキストノードごとではなく原文で探す（`file:///tmp/_archive_/Ａ.md` は、`_archive_` が強調になって
/// ノードが分かれる。PR #161 のレビュー指摘）。空白・`<`・`>`・`"`・`` ` ``・`|` と、開きの無い閉じ括弧で終わりとみなす。
/// 日本語のファイル名は全角の括弧や句読点を含むので、そこでは終わらない（どこまでが URL か決められないときは、
/// 検査しないほうを選ぶ）。`**`・`~~` は URL の中にもある（`s3://b/**/a`・`~~old`）ので、URL のすぐ前から始まる装飾
/// （`decorated`）の閉じだけで終わる
pub fn url_ranges(source: &str, decorated: &BTreeMap<usize, usize>) -> Vec<Range<usize>> {
    let mut out: Vec<Range<usize>> = Vec::new();
    let mut from = 0;
    while let Some(at) = source[from..].find("://") {
        let colon = from + at;
        let scheme = source[from..colon]
            .bytes()
            .rev()
            .take_while(|b| b.is_ascii_alphanumeric() || b"+-.".contains(b))
            .count();
        let body = colon + 3;
        // URL のすぐ前から始まる装飾があれば、その閉じまで
        let limit = decorated
            .get(&(colon - scheme))
            .map_or(source.len(), |&end| end.max(body));
        let end = body + url_len(&source[body..limit]);
        if scheme > 0 && end > body {
            out.push(colon - scheme..end);
        }
        from = end;
    }
    out
}

fn url_len(rest: &str) -> usize {
    const PAIRS: [(char, char); 5] = [
        ('(', ')'),
        ('（', '）'),
        ('「', '」'),
        ('『', '』'),
        ('[', ']'),
    ];
    let mut open = Vec::new();
    for (i, c) in rest.char_indices() {
        if PAIRS.iter().any(|p| p.0 == c) {
            open.push(c);
        }
        let ends = match PAIRS.iter().find(|p| p.1 == c) {
            Some(p) => open.pop() != Some(p.0),
            None => c.is_whitespace() || matches!(c, '<' | '>' | '"' | '`' | '|'),
        };
        if ends {
            return i;
        }
    }
    rest.len()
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

    /// 自分自身への相対リンクだけを見分ける
    #[test]
    fn 自分自身へのリンク() {
        let path = Path::new("/docs/guide/題.md");
        for to in [
            "",
            "?view=full",
            "題.md?view=full",
            "題.md",
            "./題.md",
            "../guide/題.md",
            "%E9%A1%8C.md",
        ] {
            assert!(is_self(to, path), "{to}");
        }
        for to in ["b.md", "../題.md", "/題.md", "https://e.com/題.md"] {
            assert!(!is_self(to, path), "{to}");
        }
    }
}
