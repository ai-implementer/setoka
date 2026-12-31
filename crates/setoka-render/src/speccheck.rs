//! openapi / jsonschema ブロックの**中身**の検証（`setoka check` 用）。
//!
//! 描画（[`crate::render_site`]）は「Err を返さない」方針で、失敗しても
//! エラーボックス HTML や小さな注記にしてビルドを継続する。そのため
//! **仕様ファイルを消す・壊しても終了コードは 0 のまま**だった。
//! ここは描画と同じ解釈で検証だけを行い、`setoka check` に報告させる
//! （描画側の寛容さは変えない = 執筆中にビルドが止まらない）。
//!
//! `file:` 参照そのものの失敗（参照切れ・ルート外）は
//! [`setoka_core::validate_spec_refs`] が `spec-error` として報告する。
//! ここは**解決できたブロックだけ**を見て、パース失敗・未対応バージョン・
//! `$ref` 先の失敗を報告する（同じ失敗を二重に出さない分担）。
//!
//! 検証を setoka-render に置くのは、setoka の診断（`spec-error` / `spec-warning`）に変える部分だから。
//! 中身の検査（版判定・`$ref` のファイル間解決）は crate amanatsu の `check`。本文の解釈とファイル読みは
//! core の 1 実装（`resolve_spec_source` / `resolve_spec_file`）を共有する。

use std::path::Path;

use setoka_core::{Diagnostic, MarkdownOptions, Page, RenderedFence};

use crate::apispec::{self, SpecFiles};

/// 検証用のファイル読み込み口。描画側の `ProjectSpecFiles` と違い
/// 読んだファイルの記録（`FileDeps`）は持たない
struct CheckSpecFiles<'a> {
    root: &'a Path,
}

impl SpecFiles for CheckSpecFiles<'_> {
    fn read(&self, rel: &str) -> Result<String, String> {
        setoka_core::resolve_spec_file(self.root, rel)
    }
}

/// ` ```openapi ` / ` ```jsonschema ` ブロックを検証する（`setoka check` 用）。
///
/// - `spec-error`（Error）: 仕様のパース失敗、未対応バージョン、
///   `$ref` 先ファイルの読み込み・パース失敗、`$ref` の指す先が無い・定義に行き着かない循環
/// - `spec-warning`（Warning）: 参照ファイル数の上限超過など、描画が注記へ
///   縮退するだけで意味は通るもの
///
/// `file:` 参照そのものの失敗は [`setoka_core::validate_spec_refs`] の担当。
/// 取り込んだ Markdown 断片の中の仕様も見る（位置は取り込んだフェンス）。
/// 引数の並びは [`setoka_core::validate_includes`] と揃えてある
pub fn validate_api_specs(pages: &[Page], root: &Path, opts: &MarkdownOptions) -> Vec<Diagnostic> {
    let files = CheckSpecFiles { root };
    let mut diags = Vec::new();
    for (page, _) in setoka_core::source_pages(pages) {
        for RenderedFence { fence, span, place } in
            setoka_core::collect_rendered_fences(&page.source, root, opts)
        {
            let Some(kind) = fence.lang.as_deref().and_then(apispec::spec_kind) else {
                continue;
            };
            // `file:` の解決に失敗したブロックは黙ってスキップする。
            // 失敗は core の validate_spec_refs が報告済みで、中身が読めない以上
            // 検証しようがない（ここで報告すると同じ行に 2 件出る）
            let Ok(source) = setoka_core::resolve_spec_source(&fence.body, |rel| files.read(rel))
            else {
                continue;
            };
            for issue in amanatsu::check(kind, source.text(), source.origin(), &files) {
                // 描画が止まる誤りは spec-error、注記へ縮退するだけのものは spec-warning
                let rule = if issue.fatal {
                    setoka_core::rules::SPEC_ERROR
                } else {
                    setoka_core::rules::SPEC_WARNING
                };
                diags.push(Diagnostic::new(
                    rule,
                    page.rel.clone(),
                    Some(span),
                    match &place {
                        Some(place) => format!("{place} API 仕様: {}", issue.message),
                        None => issue.message,
                    },
                ));
            }
        }
    }
    diags
}

#[cfg(test)]
mod tests {
    use super::*;

    /// content 直下に 1 ページだけ置いたプロジェクトを作る
    fn project(body: &str) -> (tempfile::TempDir, Vec<Page>) {
        let dir = tempfile::tempdir().expect("一時ディレクトリ");
        let content = dir.path().join("content");
        std::fs::create_dir_all(&content).expect("content 作成");
        let source = format!("---\ntitle: API\n---\n\n{body}");
        std::fs::write(content.join("index.md"), &source).expect("ページ書き込み");
        let pages = setoka_core::build_source_pages(&content, &[], &MarkdownOptions::default())
            .expect("ページ読み込み");
        (dir, pages)
    }

    fn rules(diags: &[Diagnostic]) -> Vec<&str> {
        diags.iter().map(|d| d.rule.id).collect()
    }

    #[test]
    fn 正しい仕様は診断を出さない() {
        let (dir, pages) =
            project("```openapi\nopenapi: 3.0.3\ninfo:\n  title: X\npaths: {}\n```\n");
        let diags = validate_api_specs(&pages, dir.path(), &MarkdownOptions::default());
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn 参照先が読めないブロックは黙ってスキップする() {
        let (dir, pages) = project("```openapi\nfile: specs/api.yaml\n```\n");
        let diags = validate_api_specs(&pages, dir.path(), &MarkdownOptions::default());
        // file: の失敗は setoka_core::validate_spec_refs の担当。
        // ここでも出すと同じ行に 2 件出る
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn 仕様言語の集合は_core_と一致する() {
        use crate::apispec::SpecKind;
        for lang in setoka_core::SPEC_LANGS {
            assert!(apispec::spec_kind(lang).is_some(), "{lang}");
        }
        assert_eq!(SpecKind::ALL.len(), setoka_core::SPEC_LANGS.len());
        for kind in SpecKind::ALL {
            assert!(
                setoka_core::SPEC_LANGS.contains(&apispec::lang(kind)),
                "{kind:?}"
            );
        }
    }

    #[test]
    fn spec_ルールはレジストリの定義と一致する() {
        // fatal → ルールの写像がレジストリの定義とずれないことを固定
        use setoka_core::rules;
        assert_eq!(rules::SPEC_ERROR.severity, setoka_core::Severity::Error);
        assert_eq!(rules::SPEC_WARNING.severity, setoka_core::Severity::Warning);
    }

    #[test]
    fn インラインの壊れた仕様も_spec_error() {
        let (dir, pages) = project("```openapi\ninfo:\n  title: [壊れ\n```\n");
        let diags = validate_api_specs(&pages, dir.path(), &MarkdownOptions::default());
        assert_eq!(rules(&diags), vec!["spec-error"]);
        assert!(diags[0].message.contains("パースに失敗"));
    }

    #[test]
    fn 未対応バージョンは_spec_error() {
        let (dir, pages) = project("```openapi\nopenapi: 9.9.9\npaths: {}\n```\n");
        let diags = validate_api_specs(&pages, dir.path(), &MarkdownOptions::default());
        assert_eq!(rules(&diags), vec!["spec-error"]);
        assert!(diags[0].message.contains("Swagger 2.0"));
    }

    #[test]
    fn jsonschema_に版の判定はない() {
        let (dir, pages) = project("```jsonschema\ntype: object\n```\n");
        let diags = validate_api_specs(&pages, dir.path(), &MarkdownOptions::default());
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn 特別レンダリング言語以外は対象外() {
        let (dir, pages) = project("```rust\nfn main() {}\n```\n");
        let diags = validate_api_specs(&pages, dir.path(), &MarkdownOptions::default());
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn 参照先の_ref_が読めなければ_spec_error() {
        let (dir, pages) = project("```openapi\nfile: specs/api.yaml\n```\n");
        let specs = dir.path().join("specs");
        std::fs::create_dir_all(&specs).expect("specs 作成");
        std::fs::write(
            specs.join("api.yaml"),
            "openapi: 3.0.3\ninfo:\n  title: X\npaths:\n  /x:\n    get:\n      responses:\n        \"200\":\n          content:\n            application/json:\n              schema:\n                $ref: \"./missing.yaml#/Foo\"\n",
        )
        .expect("仕様書き込み");
        let diags = validate_api_specs(&pages, dir.path(), &MarkdownOptions::default());
        assert_eq!(rules(&diags), vec!["spec-error"]);
        assert!(diags[0].message.contains("$ref"));
    }

    #[test]
    fn 指す先の無い_ref_は_spec_error() {
        let (dir, pages) = project(
            "```openapi\nopenapi: 3.0.3\npaths: {}\ncomponents:\n  schemas:\n    A: {$ref: \"#/components/schemas/Nope\"}\n```\n",
        );
        let diags = validate_api_specs(&pages, dir.path(), &MarkdownOptions::default());
        assert_eq!(rules(&diags), vec!["spec-error"]);
        assert!(diags[0].message.contains("指す先がありません"), "{diags:?}");
    }

    /// 取り込んだ断片の中の仕様も、取り込んだ位置に報告する（v0.24 Phase 118）
    #[test]
    fn 断片の中の仕様も検査する() {
        let (dir, pages) = project("```include file=\"snippets/api.md\"\n```\n");
        std::fs::create_dir_all(dir.path().join("snippets")).expect("snippets 作成");
        std::fs::write(
            dir.path().join("snippets/api.md"),
            "説明です。\n\n```openapi\nopenapi: 9.9.9\n```\n\n```openapi\nfile: specs/none.yaml\n```\n",
        )
        .expect("断片の書き込み");
        let opts = MarkdownOptions::default();
        let diags = validate_api_specs(&pages, dir.path(), &opts);
        assert_eq!(rules(&diags), vec!["spec-error"]);
        assert!(
            diags[0]
                .message
                .starts_with("断片 snippets/api.md の 3 行目の API 仕様: "),
            "{diags:?}"
        );
        assert_eq!(
            diags[0].span.unwrap().start_line,
            5,
            "取り込んだフェンスを指す"
        );
        // file: の失敗は core が同じ位置に報告する
        let refs = setoka_core::validate_spec_refs(&pages, dir.path(), &opts);
        assert_eq!(rules(&refs), vec!["spec-error"]);
        assert!(refs[0].message.contains("7 行目の API 仕様: "), "{refs:?}");
    }
}
