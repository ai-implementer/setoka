//! 図の原文を行ごとに読む（前置きの飛ばし方）。図種の判別（`kind.rs`）と各図種のパーサが
//! 同じ規則で読むので、ここに 1 つだけ置く（v0.23 Phase 110。以前は 11 か所に同じ状態機械を
//! 写していた）。
//!
//! - 行は [`trim_line`] してから見る。空行は飛ばす
//! - 最初の内容行が `---` なら、次の `---` までを frontmatter の行として返す（区切りの `---` は返さない）
//! - `%%{` で始まる行はディレクティブとして飛ばす（`}%%` で終わるまで複数行にまたがってよい）
//! - `%%` で始まる行はコメントとして飛ばす
//!
//! frontmatter の中身（`title:` など）の読み方は図種ごとに違うので、呼び出し側が決める

use crate::kind::trim_line;

/// 原文の 1 行。`no` は 1 始まりの行番号、`raw` は trim する前の行、`text` は trim した行
pub(crate) enum Line<'a> {
    /// frontmatter の中の行
    Frontmatter {
        no: usize,
        raw: &'a str,
        text: &'a str,
    },
    /// 図の本文の行
    Body {
        no: usize,
        raw: &'a str,
        text: &'a str,
    },
}

/// 原文の行を、前置き（空行・ディレクティブ・コメント・frontmatter の区切り）を飛ばして順に返す
pub(crate) fn lines(source: &str) -> impl Iterator<Item = Line<'_>> {
    let mut in_directive = false;
    let mut in_frontmatter = false;
    let mut first_content = true;
    source.lines().enumerate().filter_map(move |(idx, raw)| {
        let no = idx + 1;
        let text = trim_line(raw);
        if text.is_empty() {
            return None;
        }
        if in_directive {
            if text.ends_with("}%%") {
                in_directive = false;
            }
            return None;
        }
        if in_frontmatter {
            if text == "---" {
                in_frontmatter = false;
                return None;
            }
            return Some(Line::Frontmatter { no, raw, text });
        }
        // frontmatter は最初の内容行が "---" のときだけ
        if first_content && text == "---" {
            in_frontmatter = true;
            first_content = false;
            return None;
        }
        first_content = false;
        if text.starts_with("%%{") {
            if !text.ends_with("}%%") {
                in_directive = true;
            }
            return None;
        }
        if text.starts_with("%%") {
            return None;
        }
        Some(Line::Body { no, raw, text })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// (行番号, frontmatter か, trim した行) の並びにする
    fn collect(source: &str) -> Vec<(usize, bool, &str)> {
        lines(source)
            .map(|line| match line {
                Line::Frontmatter { no, text, .. } => (no, true, text),
                Line::Body { no, text, .. } => (no, false, text),
            })
            .collect()
    }

    #[test]
    fn 前置きを飛ばして本文と_frontmatter_の行を返す() {
        let source =
            "\n---\ntitle: 図\n---\n%% コメント\n%%{init: {}}%%\nflowchart TD\n  A --> B\n";
        assert_eq!(
            collect(source),
            [
                (3, true, "title: 図"),
                (7, false, "flowchart TD"),
                (8, false, "A --> B"),
            ]
        );
    }

    #[test]
    fn 複数行のディレクティブは閉じまで飛ばす() {
        let source = "%%{\n  init: { \"theme\": \"forest\" }\n}%%\npie\n";
        assert_eq!(collect(source), [(4, false, "pie")]);
    }

    #[test]
    fn 最初の内容行でない区切りは_frontmatter_にしない() {
        let source = "pie\n---\ntitle: x\n";
        assert_eq!(
            collect(source),
            [(1, false, "pie"), (2, false, "---"), (3, false, "title: x")]
        );
    }

    #[test]
    fn 本文の行は_trim_する前の行も持つ() {
        let mut it = lines("mindmap\n    子\n");
        it.next();
        match it.next() {
            Some(Line::Body { raw, text, .. }) => {
                assert_eq!(raw, "    子");
                assert_eq!(text, "子");
            }
            _ => panic!("本文の行を返すべき"),
        }
    }
}
