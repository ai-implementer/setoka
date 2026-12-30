//! ` ```mermaid ` の図の書き間違いの検査（`setoka check` 用。v0.24 Phase 117）。
//!
//! client 描画の図は、書き間違えてもビルドは何も言わず、ブラウザで開いて初めて分かる。SSR でも
//! クライアント描画に切り替わって警告のログが出るだけで、終了コードは変わらない。ここでは tankan に
//! 通し、書き間違い（`Error::Parse`）だけを `mermaid-syntax`（warning）で報告する。
//!
//! tankan が対応していない書き方（`is_unsupported`）は mermaid では正しいことがあるので報告しない。
//! 正しい図を書き間違いと報告しうるので error にはせず、抑制できる warning にしている

use setoka_core::{Diagnostic, MarkdownOptions, Page, SpecialLang};

/// 全ページの Mermaid の図を検査する。Mermaid が無効（`markdown.mermaid.enabled = false`）なら
/// ただのコードブロックなので、呼び出し側で呼ばない
pub fn validate_mermaid(pages: &[Page], opts: &MarkdownOptions) -> Vec<Diagnostic> {
    let options = tankan::Options::default();
    let mut diags = Vec::new();
    for (page, _) in setoka_core::source_pages(pages) {
        // 図の無い大多数のページでは comrak のパースを起こさない
        if !page.source.contains("mermaid") {
            continue;
        }
        for fence in setoka_core::extract_fence_blocks(&page.source, opts) {
            if fence.lang.as_deref().and_then(SpecialLang::of) != Some(SpecialLang::Mermaid) {
                continue;
            }
            // tankan の panic は tankan の不具合で、書き手の誤りとは限らない（描画の側が警告する）
            let Ok(Err(error)) =
                setoka_core::recover::catch(|| tankan::render_svg(&fence.body, &options))
            else {
                continue;
            };
            if error.is_unsupported() {
                continue;
            }
            // 位置はフェンスの開始行にする（行コメントの抑制がフェンスの行を対象にするため）
            diags.push(Diagnostic::new(
                setoka_core::rules::MERMAID_SYNTAX,
                page.rel.clone(),
                Some(fence.span),
                format!("Mermaid の図に書き間違いがあるようです（行は図の中の行）: {error}"),
            ));
        }
    }
    diags
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(body: &str) -> Vec<Diagnostic> {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("index.md"), body).unwrap();
        let opts = MarkdownOptions::default();
        let pages = setoka_core::build_source_pages(dir.path(), &[], &opts).unwrap();
        validate_mermaid(&pages, &opts)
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
