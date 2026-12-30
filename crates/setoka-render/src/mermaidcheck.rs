//! ` ```mermaid ` の図の書き間違いの検査（`setoka check` 用。v0.24 Phase 117）。
//!
//! client 描画の図は、書き間違えてもビルドは何も言わず、ブラウザで開いて初めて分かる。SSR でも
//! クライアント描画に切り替わって警告のログが出るだけで、終了コードは変わらない。ここでは tankan に
//! 通し、書き間違い（`Error::Parse`）だけを `mermaid-syntax`（warning）で報告する。
//!
//! tankan が対応していない書き方（`is_unsupported`）は mermaid では正しいことがあるので報告しない。
//! 正しい図を書き間違いと報告しうるので error にはせず、抑制できる warning にしている

use std::path::Path;

use setoka_core::{Diagnostic, MarkdownOptions, Page, SourceSpan, SpecialLang};

/// 全ページの Mermaid の図を検査する。Mermaid が無効（`markdown.mermaid.enabled = false`）なら
/// ただのコードブロックなので、呼び出し側で呼ばない。
///
/// 取り込んだ Markdown 断片（` ```include `）の中の図も見る。描画では断片が本文に展開されるので、原稿だけを
/// 見ると断片の図の誤りに気付けない（PR #156 のレビュー指摘）。診断は取り込んだフェンスの位置に出す
pub fn validate_mermaid(pages: &[Page], root: &Path, opts: &MarkdownOptions) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    for (page, _) in setoka_core::source_pages(pages) {
        let mut report = |span: SourceSpan, place: &str, error: tankan::Error| {
            // 位置はフェンスの開始行にする（行コメントの抑制がフェンスの行を対象にするため）
            diags.push(Diagnostic::new(
                setoka_core::rules::MERMAID_SYNTAX,
                page.rel.clone(),
                Some(span),
                format!("{place}Mermaid の図に書き間違いがあるようです（行は図の中の行）: {error}"),
            ));
        };
        for (span, error) in mistakes(&page.source, opts) {
            report(span, "", error);
        }
        for inc in setoka_core::collect_include_specs(&page.source, opts) {
            if inc.lang.as_deref() != Some(setoka_core::FRAGMENT_LANG) {
                continue;
            }
            // 読めない断片は include-error が報告する
            let Ok(text) = setoka_core::resolve_include(root, &inc.spec) else {
                continue;
            };
            // `lines=` で切り出した断片は、元のファイルの行番号に直す
            let offset = inc.spec.lines.map_or(0, |(start, _)| start - 1);
            for (span, error) in mistakes(&text, opts) {
                let place = format!(
                    "断片 {} の {} 行目の ",
                    inc.spec.path,
                    span.start_line + offset
                );
                report(inc.span, &place, error);
            }
        }
    }
    diags
}

/// Markdown の中の図の書き間違い（フェンスの位置と、図の中の行番号付きのエラー）
fn mistakes(source: &str, opts: &MarkdownOptions) -> Vec<(SourceSpan, tankan::Error)> {
    let options = tankan::Options::default();
    setoka_core::extract_fence_blocks(source, opts)
        .into_iter()
        .filter(|fence| {
            fence.lang.as_deref().and_then(SpecialLang::of) == Some(SpecialLang::Mermaid)
        })
        .filter_map(|fence| {
            // tankan の panic は tankan の不具合で、書き手の誤りとは限らない（描画の側が警告する）
            match setoka_core::recover::catch(|| tankan::render_svg(&fence.body, &options)) {
                Ok(Err(error)) if !error.is_unsupported() => Some((fence.span, error)),
                _ => None,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(body: &str) -> Vec<Diagnostic> {
        check_with(body, "")
    }

    /// `body` を原稿、`fragment` を `snippets/diagram.md` に置いて検査する
    fn check_with(body: &str, fragment: &str) -> Vec<Diagnostic> {
        let dir = tempfile::tempdir().unwrap();
        for (rel, text) in [
            ("content/index.md", body),
            ("snippets/diagram.md", fragment),
        ] {
            let path = dir.path().join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        let opts = MarkdownOptions::default();
        let pages =
            setoka_core::build_source_pages(&dir.path().join("content"), &[], &opts).unwrap();
        validate_mermaid(&pages, dir.path(), &opts)
    }

    #[test]
    fn 書き間違いを図の中の行番号付きで報告する() {
        let diags = check("# 図\n\n```mermaid\nflowchart TD\n    A[開始 --> B\n```\n");
        assert_eq!(diags.len(), 1, "{diags:?}");
        assert_eq!(diags[0].rule.id, "mermaid-syntax");
        assert_eq!(diags[0].span.unwrap().start_line, 3);
        assert!(diags[0].message.contains("2 行目"), "{}", diags[0].message);
    }

    #[test]
    fn 取り込んだ断片の中の図も検査する() {
        let fragment = "説明です。\n\n```mermaid\nflowchart TD\n    A[開始 --> B\n```\n";
        let whole = check_with(
            "# 図\n\n```include file=\"snippets/diagram.md\"\n```\n",
            fragment,
        );
        assert_eq!(whole.len(), 1, "{whole:?}");
        assert_eq!(
            whole[0].span.unwrap().start_line,
            3,
            "取り込んだフェンスを指す"
        );
        assert!(
            whole[0]
                .message
                .starts_with("断片 snippets/diagram.md の 3 行目の "),
            "{}",
            whole[0].message
        );
        // 行を切り出しても、元のファイルの行番号を出す
        let cut = check_with(
            "# 図\n\n```include file=\"snippets/diagram.md\" lines=3-6\n```\n",
            fragment,
        );
        assert!(
            cut[0].message.contains("の 3 行目の "),
            "{}",
            cut[0].message
        );
        // 引用（コードブロックとして見せる）は図ではない。読めない断片は include-error の担当
        for body in [
            "# 図\n\n```md file=\"snippets/diagram.md\"\n```\n",
            "# 図\n\n```include file=\"snippets/missing.md\"\n```\n",
        ] {
            assert!(check_with(body, fragment).is_empty(), "{body}");
        }
    }

    /// 言語名を文字参照で書いても図として描画される（PR #156 のレビュー指摘。以前は原稿に `mermaid` の
    /// 文字列が無いと検査しなかった）
    #[test]
    fn 文字参照で書いた言語名の図も検査する() {
        let diags = check("# 図\n\n```merma&#105;d\nflowchart TD\n    A[開始 --> B\n```\n");
        assert_eq!(diags.len(), 1, "{diags:?}");
    }

    #[test]
    fn 正しい図と未対応の書き方は報告しない() {
        for figure in [
            "flowchart TD\n    A --> B",
            // tankan が未対応の図種・構文
            "gitGraph\n    commit",
            "flowchart LR\n    A e1@--> B",
            "sequenceDiagram\n    accTitle: 題\n    A->>B: x",
        ] {
            let diags = check(&format!("# 図\n\n```mermaid\n{figure}\n```\n"));
            assert!(diags.is_empty(), "{figure}: {diags:?}");
        }
        // Mermaid ではないコードブロック
        assert!(check("# 図\n\n```text\nmermaid flowchart A[x\n```\n").is_empty());
    }
}
