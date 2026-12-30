//! 外部ファイル参照の解決と検証。記法は 2 つある:
//!
//! - コンテンツインクルード（` ```rust file="src/api.rs" lines=10-25 `）
//! - openapi / jsonschema ブロックの `file: <パス>` 参照
//!
//! 2 つが同居しているのは、**ルート配下を canonicalize で強制する同じ規律**
//! （[`read_under_root`]）を共有するため。読み込み・行切り出し・参照の検証の
//! 実装はここに 1 つだけ置き、描画（setoka-render）・検索（setoka-index）・
//! `setoka check` が共有する（2 箇所で解釈するとズレる）。

use std::collections::BTreeMap;
use std::path::Path;

use crate::MarkdownOptions;
use crate::cache::SourceHash;
use crate::diagnostics::Diagnostic;
use crate::markdown;
use crate::markdown::fence::{IncludeSpec, parse_fence_info};
use crate::model::{Page, SourceSpan};
use crate::rules;

/// プロジェクトルート配下を canonicalize で強制してファイルを読む。
/// `label` は表示用の呼び名（「参照ファイル」/「仕様ファイル」）で、
/// メッセージの文言以外は 2 記法で完全に同じ規律
fn read_under_root(root: &Path, rel: &str, label: &str) -> Result<String, String> {
    let root = root
        .canonicalize()
        .map_err(|e| format!("プロジェクトルートを解決できません: {e}"))?;
    let canonical = root
        .join(rel)
        .canonicalize()
        .map_err(|e| format!("{label} {rel} を読めません: {e}"))?;
    if !canonical.starts_with(&root) {
        return Err(format!(
            "{label} {rel} はプロジェクトルートの外を指しています"
        ));
    }
    std::fs::read_to_string(&canonical).map_err(|e| format!("{label} {rel} を読めません: {e}"))
}

// --- 描画中に読んだファイルの記録 ---

/// 1 ページの本文を描画する間に読んだ外部ファイルの記録（v0.24 Phase 116）。本文 HTML の
/// キャッシュは、原稿に加えてここに記録したファイルがどれも変わっていないときだけ使う
/// （[`crate::BuildCache::body`]）。
///
/// **描画中の読み込みは必ずこの型を通す**（コード引用・Markdown 断片・仕様の `file:`・仕様の中の
/// ファイル `$ref`）。読んだものをそのまま記録するので、`$ref` の先のファイルが参照するファイルも
/// 漏れない。参照先を原稿から別に集める作りにすると、描画と食い違ったときに古い本文が残る
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileDeps {
    /// 書かれたパス（プロジェクトルート相対）→ ファイル全体の SHA-256
    files: BTreeMap<String, SourceHash>,
    /// 読めない参照・範囲外の行・描画の途中で中身が変わったファイルがあった
    incomplete: bool,
}

impl FileDeps {
    /// [`resolve_include`] と同じ結果を返し、読んだファイルを記録する
    pub fn read_include(&mut self, root: &Path, spec: &IncludeSpec) -> Result<String, String> {
        let result = read_under_root(root, &spec.path, "参照ファイル").and_then(|text| {
            self.record(&spec.path, &text);
            cut_lines(text, spec)
        });
        self.incomplete |= result.is_err();
        result
    }

    /// [`resolve_spec_file`] と同じ結果を返し、読んだファイルを記録する
    pub fn read_spec_file(&mut self, root: &Path, rel: &str) -> Result<String, String> {
        let result = resolve_spec_file(root, rel);
        match &result {
            Ok(text) => self.record(rel, text),
            Err(_) => self.incomplete = true,
        }
        result
    }

    /// 参照先を読めなかった（プロジェクトルートが未設定など、読む前の失敗を含む）
    pub fn mark_incomplete(&mut self) {
        self.incomplete = true;
    }

    fn record(&mut self, rel: &str, text: &str) {
        let hash = SourceHash::of(text);
        if let Some(before) = self.files.insert(rel.to_string(), hash.clone())
            && before != hash
        {
            // 同じ描画の中で 2 回読んで中身が違った（描画の途中で書き換えられた）
            self.incomplete = true;
        }
    }

    pub fn merge(&mut self, other: FileDeps) {
        self.incomplete |= other.incomplete;
        for (rel, hash) in other.files {
            if self.files.get(&rel).is_some_and(|h| *h != hash) {
                self.incomplete = true;
            }
            self.files.insert(rel, hash);
        }
    }

    /// 外部ファイルを参照しなかったか
    pub fn is_empty(&self) -> bool {
        self.files.is_empty() && !self.incomplete
    }

    /// 本文のキャッシュに添える記録。読めない参照があれば `None`（キャッシュしない）—
    /// 毎回描画するので、ファイルを置けば次のビルドで反映され、警告も毎回出る
    pub fn into_cache_key(self) -> Option<BTreeMap<String, SourceHash>> {
        (!self.incomplete).then_some(self.files)
    }
}

/// 記録したファイルがどれも今も読めて、中身が同じか（ルート配下の強制も読むときと同じ）
pub(crate) fn files_unchanged(root: &Path, files: &BTreeMap<String, SourceHash>) -> bool {
    files.iter().all(|(rel, hash)| {
        read_under_root(root, rel, "参照ファイル").is_ok_and(|text| SourceHash::of(&text) == *hash)
    })
}

// --- コンテンツインクルード（`file=`） ---

/// 引用元ファイルを読み、指定行範囲を切り出す。
/// 失敗（ルート外・不在・範囲外）は表示用メッセージを Err で返す
pub fn resolve_include(root: &Path, spec: &IncludeSpec) -> Result<String, String> {
    cut_lines(read_under_root(root, &spec.path, "参照ファイル")?, spec)
}

/// `lines=` の範囲を切り出す（指定が無ければ全体）
fn cut_lines(text: String, spec: &IncludeSpec) -> Result<String, String> {
    let Some((start, end)) = spec.lines else {
        return Ok(text);
    };
    let lines: Vec<&str> = text.lines().collect();
    if start > lines.len() {
        return Err(format!(
            "参照ファイル {} の行 {start}-{end} は範囲外です（全 {} 行）",
            spec.path,
            lines.len()
        ));
    }
    // 終端はファイル末尾までに丸める（先頭が範囲内なら引用は成立する）
    let end = end.min(lines.len());
    let mut out = lines[start - 1..end].join("\n");
    out.push('\n');
    Ok(out)
}

/// コンテンツインクルード 1 件（引用指定・言語・位置）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncludeRef {
    /// フェンス情報文字列の先頭トークン（` ```rust file=… ` なら `Some("rust")`）。
    /// 索引対象かの判定（[`crate::is_special_render_lang`]）に使う
    pub lang: Option<String>,
    pub spec: IncludeSpec,
    /// フェンスブロック全体の位置（診断表示には開始行を使う）
    pub span: SourceSpan,
}

/// ページのコンテンツインクルード（`file=`）を文書順に列挙する。
///
/// 情報文字列の解釈を crate 外へ出す唯一の口（[`crate::extract_fence_blocks`] は
/// 本文しか持たない）。`setoka check` の検証（[`validate_includes`]）と、
/// 検索 tf キャッシュの依存ハッシュ（setoka-index）が**同じ 1 実装**を通る
pub fn collect_include_specs(source: &str, opts: &MarkdownOptions) -> Vec<IncludeRef> {
    markdown::extract_fence_meta(source, opts)
        .into_iter()
        .filter_map(|fence| {
            let (lang, meta) = parse_fence_info(&fence.info);
            let lang = lang.map(str::to_string);
            meta.include.map(|spec| IncludeRef {
                lang,
                spec,
                span: fence.span,
            })
        })
        .collect()
}

/// 描画されるフェンス 1 つ（[`collect_rendered_fences`]）
pub struct RenderedFence {
    pub fence: markdown::FenceBlock,
    /// 診断を出す位置（ページの中のフェンス。断片の中のフェンスなら、断片を取り込んだフェンス）
    pub span: SourceSpan,
    /// 断片の中のフェンスなら、断片のパスと行番号（`断片 snippets/a.md の 3 行目の`）
    pub place: Option<String>,
}

/// ページに描画されるフェンスを、取り込んだ Markdown 断片（` ```include `）の中のものも含めて返す。
///
/// 描画では断片が本文に展開されるので、原稿だけを見る検査は断片の中の図や仕様の誤りに気付けない（PR #156 の
/// レビュー指摘）。フェンスの中身の検査（Mermaid・API 仕様）はこれを通す。読めない断片は飛ばす
/// （[`validate_includes`] が報告する）
pub fn collect_rendered_fences(
    source: &str,
    root: &Path,
    opts: &MarkdownOptions,
) -> Vec<RenderedFence> {
    let mut out: Vec<RenderedFence> = markdown::extract_fence_blocks(source, opts)
        .into_iter()
        .map(|fence| RenderedFence {
            span: fence.span,
            fence,
            place: None,
        })
        .collect();
    for inc in collect_include_specs(source, opts) {
        if inc.lang.as_deref() != Some(markdown::fragment::FRAGMENT_LANG) {
            continue;
        }
        let Ok(text) = resolve_include(root, &inc.spec) else {
            continue;
        };
        // `lines=` で切り出した断片は、元のファイルの行番号に直す
        let offset = inc.spec.lines.map_or(0, |(start, _)| start - 1);
        for fence in markdown::extract_fence_blocks(&text, opts) {
            let line = fence.span.start_line + offset;
            out.push(RenderedFence {
                fence,
                span: inc.span,
                place: Some(format!("断片 {} の {line} 行目の", inc.spec.path)),
            });
        }
    }
    out
}

/// 全ページのコンテンツインクルードを検証する（`setoka check` 用）。
/// 参照切れ・ルート外・行範囲外に加え、Markdown 断片（```include）は
/// 散文専用の規約（見出し・キャプション行・脚注・frontmatter・`file=` の
/// 入れ子を置かない）も `include-error`（Error）として報告する。
/// 描画は寛容に継続するため、公開前に気づける場所はここだけ
pub fn validate_includes(pages: &[Page], root: &Path, opts: &MarkdownOptions) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    // 合成ページ（用語集）はフェンスを含まないが、実在しないファイルを指す診断を
    // 構造的に出さないため入口で外す（他の検証と同じ規律）
    for (page, _) in crate::source_pages(pages) {
        for inc in collect_include_specs(&page.source, opts) {
            let diag = |message: String| {
                Diagnostic::new(
                    rules::INCLUDE_ERROR,
                    page.rel.clone(),
                    Some(inc.span),
                    message,
                )
            };
            match resolve_include(root, &inc.spec) {
                Err(message) => diags.push(diag(message)),
                // 断片の中身の検査は lines= 切り出し後のテキストで行う
                // （引用範囲の外にある見出しでは鳴らさない）
                Ok(text) if inc.lang.as_deref() == Some(markdown::fragment::FRAGMENT_LANG) => {
                    for violation in markdown::fragment::violations(&text, opts) {
                        diags.push(diag(format!("断片 {} {violation}", inc.spec.path)));
                    }
                }
                Ok(_) => {}
            }
        }
    }
    diags
}

// --- API 仕様（openapi / jsonschema）の `file:` 参照 ---

/// ブロック本文が `file: <パス>` の 1 行だけならそのパスを返す。
/// 複数行はインライン仕様（YAML / JSON）とみなす。
/// 呼び出し元は [`resolve_spec_source`] だけ（parse と read を別々に
/// 組み合わせる重複を外から書けないよう非公開にしている）
pub(crate) fn parse_spec_file_ref(body: &str) -> Option<&str> {
    let trimmed = body.trim();
    if trimmed.lines().count() != 1 {
        return None;
    }
    let rel = trimmed.strip_prefix("file:")?.trim();
    (!rel.is_empty()).then_some(rel)
}

/// 仕様ファイルをプロジェクトルート相対で読む（canonicalize でルート配下を強制）。
/// 失敗は表示用メッセージを Err で返す（[`resolve_include`] と同じ規約）
pub fn resolve_spec_file(root: &Path, rel: &str) -> Result<String, String> {
    read_under_root(root, rel, "仕様ファイル")
}

/// API 仕様ブロックの本文をどう解釈したか
#[derive(Debug, PartialEq, Eq)]
pub enum SpecSource<'a> {
    /// 本文がそのまま仕様（YAML / JSON）。ファイルは読んでいない
    Inline(&'a str),
    /// `file: <パス>` の外部参照。`text` は読み込み済みの中身
    File {
        /// プロジェクトルート相対のパス
        rel: &'a str,
        text: String,
    },
}

impl SpecSource<'_> {
    /// 実際に解釈する仕様テキスト
    pub fn text(&self) -> &str {
        match self {
            Self::Inline(body) => body,
            Self::File { text, .. } => text,
        }
    }

    /// `$ref` の相対解決の基点となるルート相対パス。
    /// インラインは None（= プロジェクトルート基準）
    pub fn origin(&self) -> Option<&str> {
        match self {
            Self::Inline(_) => None,
            Self::File { rel, .. } => Some(rel),
        }
    }
}

/// `file:` 参照の解決に失敗したときの情報
#[derive(Debug)]
pub struct SpecRefError<'a> {
    /// 参照パス（構造化ログのフィールド用）
    pub rel: &'a str,
    /// 表示用メッセージ（[`resolve_spec_file`] と同じ文言）
    pub message: String,
}

/// ブロック本文を「実際に解釈する仕様テキスト」へ解決する。
///
/// **読み込み口はクロージャで受ける。** 描画側は読んだファイルを記録する
/// 口（`ProjectSpecFiles::read`）を、`setoka check` 側はルート固定の
/// 読み込みを渡す。core が「どう読むか」を決めないので、描画側の読み込みは必ず記録される。
///
/// インラインは本文を借用のまま返す（trim もしない = 呼び出し側がこれまで
/// 渡していた文字列とバイト等価）。読み込みは `file:` のときだけ 1 回呼ばれる
pub fn resolve_spec_source<'a>(
    body: &'a str,
    read: impl FnOnce(&str) -> Result<String, String>,
) -> Result<SpecSource<'a>, SpecRefError<'a>> {
    let Some(rel) = parse_spec_file_ref(body) else {
        return Ok(SpecSource::Inline(body));
    };
    match read(rel) {
        Ok(text) => Ok(SpecSource::File { rel, text }),
        Err(message) => Err(SpecRefError { rel, message }),
    }
}

/// 全ページの openapi / jsonschema ブロックの `file:` 参照を検証する
/// （`setoka check` 用）。参照切れ・ルート外を `spec-error`（Error）で報告する。
///
/// **仕様の中身（パース失敗・未対応バージョン・`$ref` 先）は見ない。**
/// apispec のパーサは setoka-render にしか無く、そちらの `validate_api_specs` が
/// 担当する（同じ失敗を二重に報告しない分担）
pub fn validate_spec_refs(pages: &[Page], root: &Path, opts: &MarkdownOptions) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    for (page, _) in crate::source_pages(pages) {
        for RenderedFence { fence, span, place } in
            collect_rendered_fences(&page.source, root, opts)
        {
            if !fence.lang.as_deref().is_some_and(crate::is_spec_lang) {
                continue;
            }
            // 解決そのものは描画・検査と同じ 1 実装を通す（インラインは Ok で素通り）
            if let Err(e) = resolve_spec_source(&fence.body, |rel| resolve_spec_file(root, rel)) {
                diags.push(Diagnostic::new(
                    rules::SPEC_ERROR,
                    page.rel.clone(),
                    Some(span),
                    match place {
                        Some(place) => format!("{place} API 仕様: {}", e.message),
                        None => e.message,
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

    fn spec(path: &str, lines: Option<(usize, usize)>) -> IncludeSpec {
        IncludeSpec {
            path: path.to_string(),
            lines,
        }
    }

    fn fixture() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::write(dir.path().join("src/a.rs"), "one\ntwo\nthree\nfour\n").unwrap();
        dir
    }

    #[test]
    fn 行範囲を切り出す() {
        let dir = fixture();
        assert_eq!(
            resolve_include(dir.path(), &spec("src/a.rs", Some((2, 3)))).unwrap(),
            "two\nthree\n"
        );
        assert_eq!(
            resolve_include(dir.path(), &spec("src/a.rs", Some((1, 1)))).unwrap(),
            "one\n"
        );
    }

    #[test]
    fn 範囲なしは全体() {
        let dir = fixture();
        assert_eq!(
            resolve_include(dir.path(), &spec("src/a.rs", None)).unwrap(),
            "one\ntwo\nthree\nfour\n"
        );
    }

    #[test]
    fn 終端はファイル末尾へ丸める() {
        let dir = fixture();
        assert_eq!(
            resolve_include(dir.path(), &spec("src/a.rs", Some((3, 99)))).unwrap(),
            "three\nfour\n"
        );
    }

    #[test]
    fn 開始行が範囲外ならエラー() {
        let dir = fixture();
        let err = resolve_include(dir.path(), &spec("src/a.rs", Some((9, 10)))).unwrap_err();
        assert!(err.contains("範囲外"), "{err}");
        assert!(err.contains("全 4 行"), "{err}");
    }

    #[test]
    fn 不在ファイルは拒否する() {
        let dir = fixture();
        assert!(
            resolve_include(dir.path(), &spec("src/missing.rs", None))
                .unwrap_err()
                .contains("読めません")
        );
    }

    #[test]
    fn ルート外への参照は拒否する() {
        let dir = fixture();
        // ルートを src/ に置くと ../a.rs（= dir/a.rs）はルート配下でない
        std::fs::write(dir.path().join("outside.rs"), "secret\n").unwrap();
        let err =
            resolve_include(&dir.path().join("src"), &spec("../outside.rs", None)).unwrap_err();
        assert!(err.contains("プロジェクトルートの外"), "{err}");
    }

    // --- API 仕様の `file:` 参照 ---

    /// content 直下に 1 ページだけ置いたプロジェクトを作る
    fn project(body: &str) -> (tempfile::TempDir, Vec<Page>) {
        let dir = tempfile::tempdir().unwrap();
        let content = dir.path().join("content");
        std::fs::create_dir_all(&content).unwrap();
        std::fs::write(
            content.join("index.md"),
            format!("---\ntitle: API\n---\n\n{body}"),
        )
        .unwrap();
        let pages = crate::build_source_pages(&content, &[], &MarkdownOptions::default()).unwrap();
        (dir, pages)
    }

    fn refs(dir: &std::path::Path, pages: &[Page]) -> Vec<Diagnostic> {
        validate_spec_refs(pages, dir, &MarkdownOptions::default())
    }

    #[test]
    fn file_参照の判定は一行のみ() {
        assert_eq!(parse_spec_file_ref("file: a.yaml"), Some("a.yaml"));
        assert_eq!(parse_spec_file_ref("file:a.yaml"), Some("a.yaml"));
        assert_eq!(parse_spec_file_ref("file:"), None);
        // 複数行はインライン仕様（YAML）とみなす
        assert_eq!(parse_spec_file_ref("file: a.yaml\nx: 1"), None);
        assert_eq!(parse_spec_file_ref("openapi: 3.0.3"), None);
    }

    #[test]
    fn 本文が_file_の一行なら参照先を読む() {
        let source = resolve_spec_source("file: specs/a.yaml", |rel| {
            assert_eq!(rel, "specs/a.yaml");
            Ok("openapi: 3.0.3\n".to_string())
        })
        .unwrap();
        assert_eq!(source.text(), "openapi: 3.0.3\n");
        assert_eq!(source.origin(), Some("specs/a.yaml"));
    }

    #[test]
    fn インラインは読み込み口を呼ばない() {
        let calls = std::cell::Cell::new(0);
        let body = "openapi: 3.0.3\ninfo:\n  title: X\n";
        let source = resolve_spec_source(body, |_| {
            calls.set(calls.get() + 1);
            Ok(String::new())
        })
        .unwrap();
        assert_eq!(calls.get(), 0, "インラインでファイルを読んではいけない");
        // 未 trim の本文とバイト等価（描画側が従来渡していた文字列と同じ）
        assert_eq!(source.text(), body);
        assert_eq!(source.origin(), None);
    }

    #[test]
    fn 読み込みの失敗はパスとメッセージを返す() {
        let err = resolve_spec_source("file: specs/a.yaml", |_| Err("読めません".to_string()))
            .unwrap_err();
        assert_eq!(err.rel, "specs/a.yaml");
        assert_eq!(err.message, "読めません");
    }

    #[test]
    fn 参照先のファイルが無ければ_spec_error() {
        let (dir, pages) = project("```openapi\nfile: specs/api.yaml\n```\n");
        let diags = refs(dir.path(), &pages);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule.id, "spec-error");
        assert!(diags[0].message.contains("specs/api.yaml"), "{diags:?}");
        // 行番号が付く（ファイル単位の診断ではない）
        assert!(diags[0].span.is_some());
    }

    #[test]
    fn ルート外への仕様参照は_spec_error() {
        let (dir, pages) = project("```openapi\nfile: ../outside.yaml\n```\n");
        let diags = refs(dir.path(), &pages);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule.id, "spec-error");
    }

    #[test]
    fn 参照先が読めれば診断を出さない() {
        let (dir, pages) = project("```openapi\nfile: specs/api.yaml\n```\n");
        std::fs::create_dir_all(dir.path().join("specs")).unwrap();
        // 中身が壊れていても core は黙る（中身の検証は setoka-render の担当）
        std::fs::write(dir.path().join("specs/api.yaml"), "info:\n  title: [壊れ\n").unwrap();
        assert!(refs(dir.path(), &pages).is_empty());
    }

    #[test]
    fn インライン仕様は診断を出さない() {
        let (dir, pages) = project("```openapi\nopenapi: 3.0.3\npaths: {}\n```\n");
        assert!(refs(dir.path(), &pages).is_empty());
    }

    #[test]
    fn 仕様言語以外のフェンスは対象外() {
        let (dir, pages) = project("```rust\nfile: specs/api.yaml\n```\n");
        assert!(refs(dir.path(), &pages).is_empty());
    }

    /// validate_includes 用の最小ページ
    fn page_with(source: &str) -> crate::Page {
        crate::Page {
            origin: crate::PageOrigin::File(std::path::PathBuf::from("/content/index.md")),
            rel: std::path::PathBuf::from("index.md"),
            route: String::new(),
            frontmatter: crate::Frontmatter::default(),
            title: "t".to_string(),
            toc: Vec::new(),
            labels: Vec::new(),
            crossref_offset: Default::default(),
            source_hash: crate::SourceHash::of(source),
            source: source.to_string(),
        }
    }

    #[test]
    fn 断片の散文違反は_include_error_になる() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("snippets")).unwrap();
        std::fs::write(dir.path().join("snippets/bad.md"), "# 見出し\n\n本文。\n").unwrap();

        let page = page_with("```include file=\"snippets/bad.md\"\n```\n");
        let diags = validate_includes(
            std::slice::from_ref(&page),
            dir.path(),
            &MarkdownOptions::default(),
        );
        assert_eq!(diags.len(), 1, "{diags:?}");
        assert_eq!(diags[0].rule.id, "include-error");
        assert!(
            diags[0].message.contains("断片 snippets/bad.md"),
            "{}",
            diags[0].message
        );
        assert!(diags[0].message.contains("見出し"), "{}", diags[0].message);
        assert!(diags[0].span.is_some(), "span はホスト側フェンスの位置");
    }

    #[test]
    fn 散文だけの断片は診断を出さない() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("snippets")).unwrap();
        std::fs::write(
            dir.path().join("snippets/ok.md"),
            "共通の注意書き。**強調**も可。\n",
        )
        .unwrap();

        let page = page_with("```include file=\"snippets/ok.md\"\n```\n");
        let diags = validate_includes(
            std::slice::from_ref(&page),
            dir.path(),
            &MarkdownOptions::default(),
        );
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn lines_切り出し後のテキストで検査される() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("snippets")).unwrap();
        // 1 行目は見出しだが、lines=3 で範囲外
        std::fs::write(
            dir.path().join("snippets/mixed.md"),
            "# 範囲外の見出し\n\n散文の行。\n",
        )
        .unwrap();

        let page = page_with("```include file=\"snippets/mixed.md\" lines=3\n```\n");
        let diags = validate_includes(
            std::slice::from_ref(&page),
            dir.path(),
            &MarkdownOptions::default(),
        );
        assert!(diags.is_empty(), "範囲外の見出しでは鳴らない: {diags:?}");
    }

    #[test]
    fn コード引用の断片検査は走らない() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        // Rust コードだが Markdown として見れば「# 見出し」を含む
        std::fs::write(dir.path().join("src/lib.rs"), "# comment like heading\n").unwrap();

        let page = page_with("```rust file=\"src/lib.rs\"\n```\n");
        let diags = validate_includes(
            std::slice::from_ref(&page),
            dir.path(),
            &MarkdownOptions::default(),
        );
        assert!(diags.is_empty(), "コード引用は散文検査の対象外: {diags:?}");
    }
}
