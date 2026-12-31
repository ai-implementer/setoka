//! 文書規約の lint ルール（`setoka lint` / `setoka check`）。
//!
//! ルール:
//! - `duplicate-h1` — 本文 h1 が 2 個以上（テーマはページタイトルを h1 相当で表示する）
//! - `heading-level-skip` — 隣接見出し間でレベルが 2 以上深くなる（markdownlint MD001 相当）
//! - `frontmatter-unknown-key` — 既知キー以外のトップレベルキー（typo 検出）
//! - `frontmatter-unrecognized` — frontmatter のつもりの記述が読まれていない
//!   （閉じの `---` 忘れ・TOML 形式の `+++`）。lint で唯一の error
//! - `duplicate-label` — 図表ラベル（`{#fig:x}`）の重複
//! - `code-block-meta` — フェンス情報文字列の表示メタの typo・範囲外の行ハイライト・
//!   ` ```include ` の file= 漏れと無視される表示メタ
//!   （描画は寛容に無視するため、気づける場所は lint だけ）
//! - `directory-too-deep` — content 配下のディレクトリ階層が深すぎる
//!   （`lint.max_directory_depth` 設定時のみ）
//! - `term-variant` — 用語ゆれ（`lint.terms` の辞書設定時のみ。正表記への統一を促す）
//! - `fullwidth-alphanumeric` — 全角英数字（組み込み。既定有効）
//! - `halfwidth-kana` — 半角カナ（組み込み。既定有効）
//! - `katakana-choon` — 長音符ゆれの混在（組み込み・プロジェクト横断。既定有効）
//!
//! `setoka check` はこれに加えて `alias-invalid` / `alias-conflict`（`aliases.rs`）・
//! `route-conflict` / `unsafe-page-path`（`routes.rs`）・
//! `include-error`（`include.rs`）・`broken-link` / `broken-anchor`（`linkcheck.rs`）・
//! `fmt`（setoka-cli の `commands/check.rs`）を報告する。
//! 全ルールの一覧は `docs/content/reference/rules.md`

use std::collections::BTreeSet;
use std::ops::Range;

use crate::diagnostics::{DiagBase, Diagnostic};
use crate::error::CoreError;
use crate::frontmatter::{KNOWN_KEYS, detect_unrecognized, top_level_keys};
use crate::markdown;
use crate::model::{Page, SourceSpan, TocEntry};
use crate::rules;
use crate::{LintOptions, MarkdownOptions};

pub(crate) fn lint_page(
    page: &Page,
    opts: &MarkdownOptions,
    lint: &LintOptions,
) -> Result<Vec<Diagnostic>, CoreError> {
    // 合成ページ（用語集）は原稿ではないので文書規約の対象外。
    // 直せる場所が `setoka.toml` の辞書しかないうえ、rel が実在しないファイルを
    // 指すため `--fix` も `--format github` の注釈も成立しない
    if page.is_generated() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    check_headings(&page.toc, page, &mut out);
    check_frontmatter_unrecognized(page, opts, &mut out);
    check_frontmatter_keys(page, opts, &mut out);
    check_code_meta(page, opts, &mut out);
    check_duplicate_labels(page, &mut out);
    if let Some(max_depth) = lint.max_directory_depth {
        check_directory_depth(page, max_depth, &mut out);
    }
    if !lint.terms.is_empty() {
        check_terms(page, opts, &lint.terms, &mut out);
    }
    // 組み込みルールの無効化（lint.rules）はここでは見ない。チェックは常に走り、
    // apply_suppressions の漏斗が報告直前に落とす（spec-warning 等の
    // 他 crate 産の診断と同じ 1 経路で無効化を効かせるため）
    check_char_classes(page, opts, &mut out);
    out.sort_by_key(|d| d.span.map_or((0, 0), |s| (s.start_line, s.start_col)));
    Ok(out)
}

/// プロジェクト横断ルール（ページ間の整合）。lint_page の後に呼ぶ。
/// 無効化（lint.rules）は漏斗側で効くため設定は受けない
pub(crate) fn lint_project(
    pages: &[Page],
    opts: &MarkdownOptions,
) -> Result<Vec<Diagnostic>, CoreError> {
    let mut out = Vec::new();
    check_katakana_choon(pages, opts, &mut out);
    out.sort_by(|a, b| {
        let key = |d: &Diagnostic| {
            (
                d.rel.clone(),
                d.span.map_or((0, 0), |s| (s.start_line, s.start_col)),
            )
        };
        key(a).cmp(&key(b))
    });
    Ok(out)
}

/// 表記ゆれの検査（crate hebesu）の 1 件を、テキストノードの位置から setoka の診断にする。
/// `segment` は文章の位置。文言は hebesu のものを使い、`suffix`（`lint.terms` の案内など setoka の部分）を後ろに足す
fn wording_diagnostic(
    rel: &std::path::Path,
    segment: &SourceSpan,
    finding: hebesu::Finding,
    suffix: &str,
) -> Diagnostic {
    Diagnostic {
        rule: wording_rule(finding.rule),
        base: DiagBase::Content,
        rel: rel.to_path_buf(),
        span: Some(run_span(
            segment,
            finding.range.start,
            finding.range.end - finding.range.start,
        )),
        message: format!("{}{suffix}", finding.message),
        fix: finding.suggestion,
    }
}

/// hebesu のルール → setoka の診断のルール（名前は同じ。一致は下のテストが縛る）
fn wording_rule(rule: hebesu::Rule) -> rules::Rule {
    match rule {
        hebesu::Rule::FullwidthAlphanumeric => rules::FULLWIDTH_ALPHANUMERIC,
        hebesu::Rule::HalfwidthKana => rules::HALFWIDTH_KANA,
        hebesu::Rule::KatakanaChoon => rules::KATAKANA_CHOON,
        hebesu::Rule::TermVariant => rules::TERM_VARIANT,
    }
}

/// fullwidth-alphanumeric / halfwidth-kana: 文字クラスの連続 run を 1 診断にまとめる（検査は hebesu）
fn check_char_classes(page: &Page, opts: &MarkdownOptions, out: &mut Vec<Diagnostic>) {
    for s in &markdown::extract_text_spans(&page.source, opts) {
        let found = hebesu::fullwidth_alphanumeric(&s.text)
            .into_iter()
            .chain(hebesu::halfwidth_kana(&s.text));
        out.extend(found.map(|f| wording_diagnostic(&page.rel, &s.span, f, "")));
    }
}

/// テキストノード内の run 位置を SourceSpan へ（列は comrak と同じバイト基準）
fn run_span(node: &SourceSpan, offset: usize, len: usize) -> SourceSpan {
    SourceSpan {
        start_line: node.start_line,
        start_col: node.start_col + offset,
        end_line: node.start_line,
        end_col: node.start_col + offset + len,
    }
}

/// katakana-choon: 長音符ゆれの混在検出（プロジェクト横断・多数決。集計は hebesu の `ChoonTally`）。
/// ー を全除去した正規化キーでカタカナ語をグループ化し、複数の表記が
/// 混在していたら**少数派の出現箇所**に警告する（同数なら両方に警告）。
/// 最短の表記が 3 文字未満のグループは対象外
/// （「カド/カード」のような別語の偶然一致を除外。「サーバ/サーバー」は対象）
fn check_katakana_choon(pages: &[Page], opts: &MarkdownOptions, out: &mut Vec<Diagnostic>) {
    let mut tally = hebesu::ChoonTally::new();
    // 合成ページ（用語集）は原稿ではないので、多数決の母数にも報告先にもしない
    // （[`lint_page`] と同じ理由）
    for (page, _) in crate::source_pages(pages) {
        for s in &markdown::extract_text_spans(&page.source, opts) {
            tally.add(&s.text, (&page.rel, s.span));
        }
    }
    out.extend(
        tally
            .finish()
            .into_iter()
            .map(|((rel, span), f)| wording_diagnostic(rel, &span, f, "")),
    );
}

/// term-variant: 用語ゆれの検出（辞書ベース。検査は hebesu）。
/// 本文のテキストノード（コード・URL は対象外）にゆれ表記が現れたら報告する。
/// 正表記の一部としての出現（例: 正「サーバー」の中の「サーバ」）は誤検出なので除外する
fn check_terms(
    page: &Page,
    opts: &MarkdownOptions,
    terms: &std::collections::BTreeMap<String, Vec<String>>,
    out: &mut Vec<Diagnostic>,
) {
    for s in &markdown::extract_text_spans(&page.source, opts) {
        out.extend(
            hebesu::term_variants(&s.text, terms)
                .into_iter()
                .map(|f| wording_diagnostic(&page.rel, &s.span, f, "（lint.terms）")),
        );
    }
}

/// 見出し規約（toc だけで判定する。span は toc 由来）
fn check_headings(toc: &[TocEntry], page: &Page, out: &mut Vec<Diagnostic>) {
    // duplicate-h1: 2 個目以降の h1 を報告
    let mut h1s = toc.iter().filter(|t| t.level == 1);
    if let Some(first_h1) = h1s.next() {
        for dup in h1s {
            out.push(Diagnostic {
                rule: rules::DUPLICATE_H1,
                base: DiagBase::Content,
                rel: page.rel.clone(),
                span: Some(dup.span),
                message: format!(
                    "本文の h1 が複数あります（最初の h1 は {} 行目「{}」）",
                    first_h1.span.start_line, first_h1.text
                ),
                fix: None,
            });
        }
    }

    // heading-level-skip: 隣接見出し間のみ判定（h2 → h4 など）
    for pair in toc.windows(2) {
        let (prev, next) = (&pair[0], &pair[1]);
        if next.level > prev.level + 1 {
            out.push(Diagnostic {
                rule: rules::HEADING_LEVEL_SKIP,
                base: DiagBase::Content,
                rel: page.rel.clone(),
                span: Some(next.span),
                message: format!(
                    "h{} の直後に h{} が来ています（h{} を挟んでください）",
                    prev.level,
                    next.level,
                    prev.level + 1
                ),
                fix: None,
            });
        }
    }
}

/// ディレクトリ階層の深さ検査（ファイル配置の問題なので span なし）。
/// 深さは content 直下 = 0 で数える（`guide/x.md` は 1）
fn check_directory_depth(page: &Page, max_depth: u32, out: &mut Vec<Diagnostic>) {
    let depth = page.rel.components().count().saturating_sub(1);
    if depth > max_depth as usize {
        out.push(Diagnostic {
            rule: rules::DIRECTORY_TOO_DEEP,
            base: DiagBase::Content,
            rel: page.rel.clone(),
            span: None,
            message: format!(
                "content から {depth} 階層のディレクトリに置かれています（許容は {max_depth} 階層まで）"
            ),
            fix: None,
        });
    }
}

/// フェンス情報文字列の表示メタ検査（`code-block-meta`）。
/// 描画（Phase 39）はタイポ・不正値を寛容に無視する設計のため、
/// 気づける場所として lint が警告する。ビルドの挙動は変えない
fn check_code_meta(page: &Page, opts: &MarkdownOptions, out: &mut Vec<Diagnostic>) {
    use crate::markdown::fence::{FenceMetaIssue, parse_fence_info_detailed};

    let mut push = |span: SourceSpan, message: String| {
        out.push(Diagnostic {
            rule: rules::CODE_BLOCK_META,
            base: DiagBase::Content,
            rel: page.rel.clone(),
            span: Some(span),
            message,
            fix: None,
        });
    };

    for fence in markdown::extract_fence_meta(&page.source, opts) {
        let (lang, meta, issues) = parse_fence_info_detailed(&fence.info);

        // Markdown 断片（```include）: file= が無ければ展開できずエラーボックスに
        // なる。表示メタは展開で捨てられるので「無視される」ことを伝える
        if lang == Some(crate::FRAGMENT_LANG) {
            if meta.include.is_none() {
                push(
                    fence.span,
                    "```include に file= がありません（`file=\"snippets/note.md\"` の形で断片を指定してください）"
                        .to_string(),
                );
            }
            if meta.title.is_some()
                || meta.tab.is_some()
                || !meta.highlight_lines.is_empty()
                || meta.line_numbers.is_some()
            {
                push(
                    fence.span,
                    "include ブロックでは表示メタ（title / tab / 行ハイライト / 行番号）は無視されます"
                        .to_string(),
                );
            }
            continue;
        }

        // 特別レンダリング言語（mermaid / openapi / jsonschema / math）は
        // 表示メタ自体が無視されるので、個別の指摘ではなくその事実だけ伝える
        if let Some(lang) = lang
            && crate::is_special_render_lang(lang, opts)
        {
            if !meta.is_empty() || !issues.is_empty() {
                push(
                    fence.span,
                    format!(
                        "{lang} ブロックでは表示メタ（title / 行ハイライト / 行番号）は無視されます"
                    ),
                );
            }
            continue;
        }

        // `tab=` は隣接する `tab=` 付きフェンスと 2 枚以上そろって初めて効く。
        // 1 枚だけだと切り替え先が無いので通常のコードブロックとして描画され、
        // 「指定したのに効かない」まま気づけない
        if meta.tab.is_some() && !fence.tab_grouped {
            push(
                fence.span,
                "tab= が単独で指定されています（隣接するフェンスにも tab= を書くとタブになります）"
                    .to_string(),
            );
        }

        for issue in issues {
            match issue {
                FenceMetaIssue::UnknownToken(token) => push(
                    fence.span,
                    format!(
                        "コードブロックの `{token}` は認識されない指定です（対応: `title=\"...\"` / `{{行}}` / `showLineNumbers` / `noLineNumbers`）"
                    ),
                ),
                FenceMetaIssue::InvalidRangePart(part) => push(
                    fence.span,
                    format!(
                        "行ハイライトの `{part}` は行番号として解釈できません（例: `{{2,4-6}}`）"
                    ),
                ),
                FenceMetaIssue::InvalidLines(value) => push(
                    fence.span,
                    format!(
                        "`lines={value}` は行範囲として解釈できません（例: `lines=10-25` / `lines=7`）"
                    ),
                ),
                FenceMetaIssue::LinesWithoutFile => push(
                    fence.span,
                    "`lines=` は `file=` と一緒に指定してください（引用元が無いため無視されます）"
                        .to_string(),
                ),
            }
        }
        // 行ハイライトの範囲外検査は、引用（include）では本文行数が
        // ソース側にあるため描画時にしか分からない。ここでは素のブロックだけ見る
        for &(start, end) in meta
            .highlight_lines
            .iter()
            .filter(|_| meta.include.is_none())
        {
            if end > fence.code_lines {
                let range = if start == end {
                    format!("{start}")
                } else {
                    format!("{start}-{end}")
                };
                push(
                    fence.span,
                    format!(
                        "行ハイライト {{{range}}} はコードの行数（{} 行）を超えています",
                        fence.code_lines
                    ),
                );
            }
        }
    }
}

/// 図表ラベル（`{#fig:deps}`）の重複検出。
/// 重複すると参照が先勝ちで別の図を指してしまうため警告する
fn check_duplicate_labels(page: &Page, out: &mut Vec<Diagnostic>) {
    let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for label in &page.labels {
        if !seen.insert(label.id.as_str()) {
            out.push(Diagnostic {
                rule: rules::DUPLICATE_LABEL,
                base: DiagBase::Content,
                rel: page.rel.clone(),
                span: Some(label.span),
                message: format!(
                    "図表ラベル `{{#{}}}` が重複しています（参照は最初の 1 つを指します）",
                    label.id
                ),
                fix: None,
            });
        }
    }
}

/// frontmatter のつもりの記述が frontmatter として読まれていない（閉じ忘れ・TOML 形式）。
/// 本文として表示される壊れた出力なので error。判定は `frontmatter::detect_unrecognized`
/// （build の警告・fmt のスキップと同じ 1 実装）
fn check_frontmatter_unrecognized(page: &Page, opts: &MarkdownOptions, out: &mut Vec<Diagnostic>) {
    let Some(kind) = detect_unrecognized(&page.source, || {
        markdown::frontmatter_raw(&page.source, opts).map(|(raw, _)| raw)
    }) else {
        return;
    };
    out.push(Diagnostic {
        rule: rules::FRONTMATTER_UNRECOGNIZED,
        base: DiagBase::Content,
        rel: page.rel.clone(),
        span: Some(SourceSpan {
            start_line: 1,
            start_col: 1,
            end_line: 1,
            end_col: 3,
        }),
        message: kind.message().to_string(),
        fix: None,
    });
}

/// frontmatter の未知キー検出。
/// パースは build 時に済んでいる（不正 YAML はここへ来る前に CoreError）ため、
/// 読めなければキーは空で、黙って何もしない
fn check_frontmatter_keys(page: &Page, opts: &MarkdownOptions, out: &mut Vec<Diagnostic>) {
    let Some((raw, fm_span)) = markdown::frontmatter_raw(&page.source, opts) else {
        return;
    };

    for (key, line) in top_level_keys(&raw) {
        if KNOWN_KEYS.contains(&key.as_str()) {
            continue;
        }
        out.push(Diagnostic {
            rule: rules::FRONTMATTER_UNKNOWN_KEY,
            base: DiagBase::Content,
            rel: page.rel.clone(),
            span: Some(line_span(&raw, &fm_span, line - 1)),
            message: format!(
                "frontmatter に未知のキー `{key}` があります（対応キー: {}）",
                KNOWN_KEYS.join("/")
            ),
            fix: None,
        });
    }
}

/// キーの行番号を raw 内の前方一致で探す（見つからなければ frontmatter 全体）。
/// raw は `---` 区切り行込みなので、行オフセットは fm_span.start_line 起点。
/// `suppress.rs` の `lintDisable` 検証も同じフォールバックを使う
pub(crate) fn key_span(raw: &str, fm_span: &SourceSpan, key: &str) -> SourceSpan {
    raw.lines()
        .position(|line| line.trim_start().starts_with(&format!("{key}:")))
        .map_or(*fm_span, |idx| line_span(raw, fm_span, idx))
}

/// raw の idx 行目（0 始まり）の行全体の span
fn line_span(raw: &str, fm_span: &SourceSpan, idx: usize) -> SourceSpan {
    let line_no = fm_span.start_line + idx;
    let line = raw.lines().nth(idx).unwrap_or_default();
    SourceSpan {
        start_line: line_no,
        start_col: 1,
        end_line: line_no,
        end_col: line.chars().count().max(1),
    }
}

/// `fix` を持つ診断をソースへ適用する（`setoka lint --fix` 用）。
/// span の列は comrak と同じ 1 始まり・バイト基準（fix 対象ルールの end_col は排他）。
/// 位置の後ろから適用して前方のオフセットを保ち、範囲が交差する fix は
/// 先勝ちでスキップする（スキップ分は次の再 lint で再検出される）。直すと Markdown の構造が変わる fix
/// （[`markdown::Outline`]）は当てない。
/// 戻り値は (適用後ソース, 適用件数)
pub(crate) fn apply_fixes(
    source: &str,
    diags: &[Diagnostic],
    opts: &MarkdownOptions,
    linked: &BTreeSet<String>,
) -> (String, usize) {
    // 行頭のバイトオフセット（1 始まり行番号 − 1 で引く）。診断の行番号は comrak のもので、CR だけの改行も
    // 1 行と数える。LF だけを数えると、CR の混ざった原稿で別の行を書き換える（PR #161 のレビュー指摘）
    let line_starts = markdown::line_starts(source);

    // (開始バイト, 終了バイト, 置換文字列) へ変換。範囲外・非文字境界は防御的に捨てる
    let mut edits: Vec<Edit> = Vec::new();
    for d in diags {
        let (Some(span), Some(fix)) = (d.span, d.fix.as_deref()) else {
            continue;
        };
        if span.start_col == 0 || span.end_col == 0 {
            continue;
        }
        let Some(&line_s) = line_starts.get(span.start_line.wrapping_sub(1)) else {
            continue;
        };
        let Some(&line_e) = line_starts.get(span.end_line.wrapping_sub(1)) else {
            continue;
        };
        let start = line_s + span.start_col - 1;
        let end = line_e + span.end_col - 1;
        if start >= end
            || end > source.len()
            || !source.is_char_boundary(start)
            || !source.is_char_boundary(end)
        {
            continue;
        }
        edits.push((start..end, fix));
    }

    if edits.is_empty() {
        return (source.to_string(), 0);
    }
    let before = markdown::Outline::new(source, opts, linked);
    apply_edits(source, edits, &|new, edits| {
        before.with(edits) == markdown::Outline::new(new, opts, linked).with(&[])
    })
}

/// 置き換え 1 つ（原文のバイトの範囲と、新しい文字列）
type Edit<'a> = (Range<usize>, &'a str);

/// 置き換えを当てる。（当てた後の原文, 当てた数）を返す。
///
/// - 範囲が重なる・隣り合うものは、一緒に当てない。後ろにあるほうを先に試し、当てたら残りは次の回で見つけ直す
///   （隣り合うものを一緒に当てると、`サーバｰ` が `サーバーー` になる）。当てなかったら、隣のものを試す
/// - 当てると `keeps`（構造が変わらないか）が偽になるものは当てない
fn apply_edits(
    source: &str,
    mut edits: Vec<Edit>,
    keeps: &dyn Fn(&str, &[Edit]) -> bool,
) -> (String, usize) {
    edits.sort_by_key(|(r, _)| std::cmp::Reverse((r.start, r.end)));
    let mut accepted: Vec<Edit> = Vec::new();
    while !edits.is_empty() {
        let mut limit = usize::MAX;
        let (batch, rest) = edits.into_iter().partition::<Vec<_>, _>(|(r, _)| {
            let take = r.end < limit;
            if take {
                limit = r.start;
            }
            take
        });
        accept(source, &batch, &mut accepted, keeps);
        // 当てたものに触れる候補は、次の回で見つけ直す
        edits = rest
            .into_iter()
            .filter(|(r, _)| {
                accepted
                    .iter()
                    .all(|(a, _)| r.end < a.start || a.end < r.start)
            })
            .collect();
    }
    (replaced(source, &accepted), accepted.len())
}

/// `edits` をまとめて当ててみて、構造が変わるなら半分に分けて試す（変わる原因になるものだけを外す）
fn accept<'a>(
    source: &str,
    edits: &[Edit<'a>],
    accepted: &mut Vec<Edit<'a>>,
    keeps: &dyn Fn(&str, &[Edit]) -> bool,
) {
    if edits.is_empty() {
        return;
    }
    let kept = accepted.clone();
    accepted.extend_from_slice(edits);
    accepted.sort_by_key(|(r, _)| std::cmp::Reverse(r.start));
    if keeps(&replaced(source, accepted), accepted) {
        return;
    }
    *accepted = kept;
    if edits.len() > 1 {
        let (a, b) = edits.split_at(edits.len() / 2);
        accept(source, a, accepted, keeps);
        accept(source, b, accepted, keeps);
    }
}

/// `edits`（後ろから順・重ならない）で置き換えた原文
fn replaced(source: &str, edits: &[Edit]) -> String {
    let mut out = source.to_string();
    for (range, new) in edits {
        out.replace_range(range.clone(), new);
    }
    out
}

#[cfg(test)]
mod tests {

    /// ほかのページからのリンクが無いときの `apply_fixes`
    fn apply_fixes(
        source: &str,
        diags: &[crate::Diagnostic],
        opts: &MarkdownOptions,
    ) -> (String, usize) {
        super::apply_fixes(source, diags, opts, &Default::default())
    }

    use std::fs;

    use crate::{DiagBase, LintOptions, MarkdownOptions, Page, build_source_pages};

    /// content 相対パス `rel` にページを置いて構築する（親ディレクトリは自動作成）
    fn page_from_rel(rel: &str, source: &str) -> Page {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, source).unwrap();
        build_source_pages(dir.path(), &[], &MarkdownOptions::default())
            .unwrap()
            .into_iter()
            .next()
            .unwrap()
    }

    fn page_from(source: &str) -> Page {
        page_from_rel("index.md", source)
    }

    fn lint(source: &str) -> Vec<crate::Diagnostic> {
        super::lint_page(
            &page_from(source),
            &MarkdownOptions::default(),
            &LintOptions::default(),
        )
        .unwrap()
    }

    fn lint_depth(rel: &str, max_directory_depth: Option<u32>) -> Vec<crate::Diagnostic> {
        let opts = LintOptions {
            max_directory_depth,
            ..LintOptions::default()
        };
        super::lint_page(
            &page_from_rel(rel, "# t\n"),
            &MarkdownOptions::default(),
            &opts,
        )
        .unwrap()
    }

    #[test]
    fn h1_が重複すると警告() {
        let diags = lint("# 一つ目\n\n本文\n\n# 二つ目\n\n# 三つ目\n");
        let dups: Vec<_> = diags
            .iter()
            .filter(|d| d.rule.id == "duplicate-h1")
            .collect();
        assert_eq!(dups.len(), 2, "2 個目以降を報告: {diags:?}");
        assert_eq!(dups[0].span.unwrap().start_line, 5);
        assert!(dups[0].message.contains("1 行目"), "{}", dups[0].message);
    }

    #[test]
    fn 見出しレベルの飛びを検出する() {
        let diags = lint("# t\n\n## h2\n\n#### h4\n");
        let skips: Vec<_> = diags
            .iter()
            .filter(|d| d.rule.id == "heading-level-skip")
            .collect();
        assert_eq!(skips.len(), 1, "{diags:?}");
        assert_eq!(skips[0].span.unwrap().start_line, 5);
        assert!(
            skips[0].message.contains("h3 を挟んで"),
            "{}",
            skips[0].message
        );
    }

    #[test]
    fn h2_h3_h2_は許容() {
        assert!(lint("# t\n\n## a\n\n### b\n\n## c\n").is_empty());
        // 浅くなる方向の飛び（h4 → h2）も許容（MD001 と同じ）
        assert!(lint("## a\n\n### b\n\n#### c\n\n## d\n").is_empty());
    }

    #[test]
    fn frontmatter_の未知キーを行番号付きで報告() {
        let diags = lint("---\ntitle: x\ntags: [a, b]\n---\n\n# t\n");
        let unknown: Vec<_> = diags
            .iter()
            .filter(|d| d.rule.id == "frontmatter-unknown-key")
            .collect();
        assert_eq!(unknown.len(), 1, "{diags:?}");
        assert!(
            unknown[0].message.contains("`tags`"),
            "{}",
            unknown[0].message
        );
        assert_eq!(unknown[0].span.unwrap().start_line, 3, "tags: の行");
    }

    #[test]
    fn 既知キーのみなら診断なし() {
        let diags = lint(
            "---\ntitle: x\norder: 1\ndraft: false\ndescription: 説明\nllms: true\n---\n\n# t\n",
        );
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn frontmatter_なしでも動く() {
        assert!(lint("# t\n\n本文\n").is_empty());
    }

    #[test]
    fn 階層制限が未設定なら深いパスも診断なし() {
        let diags = lint_depth("a/b/c/deep.md", None);
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn 制限_1_で_1_階層のディレクトリは許容() {
        assert!(lint_depth("index.md", Some(1)).is_empty(), "content 直下");
        assert!(lint_depth("guide/x.md", Some(1)).is_empty(), "1 階層");
    }

    fn code_meta_diags(source: &str) -> Vec<crate::Diagnostic> {
        lint(source)
            .into_iter()
            .filter(|d| d.rule.id == "code-block-meta")
            .collect()
    }

    #[test]
    fn コードメタのタイポと不正範囲を行番号付きで警告する() {
        let src = "# t\n\n```rust showLineNumber\nfn main() {}\n```\n\n```rust {2,x}\na\nb\n```\n";
        let diags = code_meta_diags(src);
        assert_eq!(diags.len(), 2, "{diags:?}");
        assert!(diags[0].message.contains("`showLineNumber`"));
        assert_eq!(diags[0].span.unwrap().start_line, 3, "フェンス開始行");
        assert_eq!(diags[0].severity(), crate::Severity::Warning);
        assert!(diags[1].message.contains("`x`"));
        assert_eq!(diags[1].span.unwrap().start_line, 7);
    }

    #[test]
    fn 範囲外の行ハイライトを警告する() {
        let src = "# t\n\n```rust {2,9-10}\na\nb\nc\n```\n";
        let diags = code_meta_diags(src);
        assert_eq!(diags.len(), 1, "{diags:?}");
        assert!(diags[0].message.contains("{9-10}"), "{}", diags[0].message);
        assert!(diags[0].message.contains("3 行"));
    }

    #[test]
    fn 特別レンダリング言語のメタは無視される旨を警告する() {
        let src = "# t\n\n```mermaid {2}\ngraph TD;\nA-->B\n```\n";
        let diags = code_meta_diags(src);
        assert_eq!(diags.len(), 1, "{diags:?}");
        assert!(diags[0].message.contains("mermaid"), "{}", diags[0].message);
        assert!(diags[0].message.contains("無視"), "{}", diags[0].message);
    }

    #[test]
    fn 正しいメタとメタなしとインデントコードは警告なし() {
        let src = concat!(
            "# t\n\n",
            "```rust title=\"src/main.rs\" {1,2-3} showLineNumbers\na\nb\nc\n```\n\n",
            "```bash\nls\n```\n\n",
            "```mermaid\ngraph TD;\n```\n\n",
            "    インデントコード showLineNumber\n"
        );
        assert!(
            code_meta_diags(src).is_empty(),
            "{:?}",
            code_meta_diags(src)
        );
    }

    fn lint_terms(source: &str, terms: &[(&str, &[&str])]) -> Vec<crate::Diagnostic> {
        let opts = LintOptions {
            terms: terms
                .iter()
                .map(|(c, vs)| (c.to_string(), vs.iter().map(|v| v.to_string()).collect()))
                .collect(),
            ..LintOptions::default()
        };
        super::lint_page(&page_from(source), &MarkdownOptions::default(), &opts).unwrap()
    }

    #[test]
    fn 用語ゆれを行番号付きで検出する() {
        let diags = lint_terms(
            "# t\n\n本文でサーバを再起動する。\n",
            &[("サーバー", &["サーバ"])],
        );
        let hits: Vec<_> = diags
            .iter()
            .filter(|d| d.rule.id == "term-variant")
            .collect();
        assert_eq!(hits.len(), 1, "{diags:?}");
        assert_eq!(hits[0].span.unwrap().start_line, 3);
        assert!(
            hits[0].message.contains("「サーバ」は「サーバー」に統一"),
            "{}",
            hits[0].message
        );
    }

    #[test]
    fn 正表記の一部としての出現は誤検出しない() {
        // 「サーバー」の中に「サーバ」が含まれるが、正表記そのものなので報告しない
        let diags = lint_terms(
            "# t\n\nサーバーを再起動する。\n",
            &[("サーバー", &["サーバ"])],
        );
        assert!(
            diags.iter().all(|d| d.rule.id != "term-variant"),
            "{diags:?}"
        );

        // 同一テキスト内に正とゆれが混在 → ゆれの方だけ報告
        let diags = lint_terms(
            "# t\n\nサーバーとサーバが混在。\n",
            &[("サーバー", &["サーバ"])],
        );
        let hits: Vec<_> = diags
            .iter()
            .filter(|d| d.rule.id == "term-variant")
            .collect();
        assert_eq!(hits.len(), 1, "{diags:?}");
    }

    #[test]
    fn コードブロックとインラインコードは対象外() {
        let diags = lint_terms(
            "# t\n\n```\nサーバ再起動\n```\n\n`サーバ` の説明。\n",
            &[("サーバー", &["サーバ"])],
        );
        assert!(
            diags.iter().all(|d| d.rule.id != "term-variant"),
            "{diags:?}"
        );
    }

    #[test]
    fn 見出しの用語ゆれも検出する() {
        let diags = lint_terms("# サーバの設定\n", &[("サーバー", &["サーバ"])]);
        let hits: Vec<_> = diags
            .iter()
            .filter(|d| d.rule.id == "term-variant")
            .collect();
        assert_eq!(hits.len(), 1, "{diags:?}");
        assert_eq!(hits[0].span.unwrap().start_line, 1);
    }

    #[test]
    fn 複数のゆれと複数エントリを検出する() {
        let diags = lint_terms(
            "# t\n\nユーザがサーバへ接続。ユーザーは正しい。\n",
            &[("サーバー", &["サーバ"]), ("ユーザー", &["ユーザ"])],
        );
        let mut rules: Vec<&str> = diags
            .iter()
            .filter(|d| d.rule.id == "term-variant")
            .map(|d| d.message.as_str())
            .collect();
        rules.sort();
        assert_eq!(rules.len(), 2, "{diags:?}");
        assert!(rules[0].contains("サーバ"));
        assert!(rules[1].contains("ユーザ"));
    }

    #[test]
    fn 辞書が空なら何もしない() {
        let diags = lint_terms("# t\n\nサーバ。\n", &[]);
        assert!(diags.iter().all(|d| d.rule.id != "term-variant"));
    }

    #[test]
    fn 全角英数字を変換候補付きで検出する() {
        let diags = lint("# t\n\nＷｅｂ１２３ を使う。\n");
        let hits: Vec<_> = diags
            .iter()
            .filter(|d| d.rule.id == "fullwidth-alphanumeric")
            .collect();
        assert_eq!(hits.len(), 1, "連続 run は 1 診断: {diags:?}");
        assert!(
            hits[0].message.contains("「Ｗｅｂ１２３」は半角「Web123」"),
            "{}",
            hits[0].message
        );
        assert_eq!(hits[0].span.unwrap().start_line, 3);
    }

    #[test]
    fn 半角カナを濁点合成込みで検出する() {
        let diags = lint("# t\n\nﾃﾞｰﾀﾍﾞｰｽ移行。\n");
        let hits: Vec<_> = diags
            .iter()
            .filter(|d| d.rule.id == "halfwidth-kana")
            .collect();
        assert_eq!(hits.len(), 1, "{diags:?}");
        assert!(
            hits[0].message.contains("全角「データベース」"),
            "濁点が合成される: {}",
            hits[0].message
        );
    }

    #[test]
    fn 半角カナの半濁点も合成する() {
        let diags = lint("# t\n\nﾊﾟｽ。\n");
        let hit = diags
            .iter()
            .find(|d| d.rule.id == "halfwidth-kana")
            .unwrap();
        assert!(hit.message.contains("全角「パス」"), "{}", hit.message);
    }

    #[test]
    fn コードブロック内の全角半角は対象外() {
        let diags = lint("# t\n\n```\nＷｅｂ ﾃﾞｰﾀ\n```\n\n`Ｘ１` の説明。\n");
        assert!(
            diags
                .iter()
                .all(|d| d.rule.id != "fullwidth-alphanumeric" && d.rule.id != "halfwidth-kana"),
            "{diags:?}"
        );
    }

    // 組み込みルールの無効化（lint.rules）は lint_page では効かない
    // （apply_suppressions の漏斗で落とす）。テストは suppress.rs 側にある

    /// 複数ページからプロジェクトを組んで lint_project を回す
    fn lint_project_of(pages_src: &[(&str, &str)]) -> Vec<crate::Diagnostic> {
        let dir = tempfile::tempdir().unwrap();
        for (rel, source) in pages_src {
            let path = dir.path().join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, source).unwrap();
        }
        let pages = build_source_pages(dir.path(), &[], &MarkdownOptions::default()).unwrap();
        super::lint_project(&pages, &MarkdownOptions::default()).unwrap()
    }

    #[test]
    fn 長音ゆれの混在は少数派に警告する() {
        let diags = lint_project_of(&[
            ("a.md", "# A\n\nサーバーを起動。サーバーを停止。\n"),
            ("b.md", "# B\n\nサーバの設定。\n"),
        ]);
        let hits: Vec<_> = diags
            .iter()
            .filter(|d| d.rule.id == "katakana-choon")
            .collect();
        assert_eq!(hits.len(), 1, "少数派（サーバ 1 回）のみ: {diags:?}");
        assert!(hits[0].rel.ends_with("b.md"));
        assert!(
            hits[0].message.contains("サーバ: 1 回") && hits[0].message.contains("サーバー: 2 回"),
            "{}",
            hits[0].message
        );
    }

    #[test]
    fn 長音ゆれの同数タイは両方に警告する() {
        let diags = lint_project_of(&[
            ("a.md", "# A\n\nインタフェース。\n"),
            ("b.md", "# B\n\nインターフェース。\n"),
        ]);
        let hits: Vec<_> = diags
            .iter()
            .filter(|d| d.rule.id == "katakana-choon")
            .collect();
        assert_eq!(hits.len(), 2, "同数は両方: {diags:?}");
    }

    #[test]
    fn 正規化キーが短い語は長音ゆれの対象外() {
        // カド と カード は正規化キー「カド」= 2 文字 → 偶然一致として除外
        let diags = lint_project_of(&[
            ("a.md", "# A\n\nカードで払う。\n"),
            ("b.md", "# B\n\n道のカドを曲がる。\n"),
        ]);
        assert!(
            diags.iter().all(|d| d.rule.id != "katakana-choon"),
            "{diags:?}"
        );
    }

    #[test]
    fn 表記が一種類なら長音ゆれの警告なし() {
        let diags = lint_project_of(&[
            ("a.md", "# A\n\nサーバーを起動。\n"),
            ("b.md", "# B\n\nサーバーを停止。\n"),
        ]);
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn include_フェンスの_file_なしは警告() {
        let diags = lint("# t\n\n```include\n```\n");
        let hits: Vec<_> = diags
            .iter()
            .filter(|d| d.rule.id == "code-block-meta")
            .collect();
        assert_eq!(hits.len(), 1, "{diags:?}");
        assert!(
            hits[0].message.contains("file= がありません"),
            "{}",
            hits[0].message
        );
    }

    #[test]
    fn include_フェンスの表示メタは無視警告() {
        let diags = lint("# t\n\n```include file=\"snippets/note.md\" title=\"x\"\n```\n");
        let hits: Vec<_> = diags
            .iter()
            .filter(|d| d.rule.id == "code-block-meta")
            .collect();
        assert_eq!(hits.len(), 1, "{diags:?}");
        assert!(
            hits[0].message.contains("無視されます"),
            "{}",
            hits[0].message
        );
    }

    #[test]
    fn 正しい_include_は警告なし() {
        let diags = lint("# t\n\n```include file=\"snippets/note.md\"\n```\n");
        assert!(
            diags.iter().all(|d| d.rule.id != "code-block-meta"),
            "{diags:?}"
        );
    }

    #[test]
    fn 単独の_tab_は警告する() {
        let diags = lint("# t\n\n```rust tab=\"Rust\"\nfn main() {}\n```\n\n段落。\n");
        let hits: Vec<_> = diags
            .iter()
            .filter(|d| d.rule.id == "code-block-meta")
            .collect();
        assert_eq!(hits.len(), 1, "{diags:?}");
        assert!(hits[0].message.contains("tab="), "{}", hits[0].message);
    }

    #[test]
    fn 隣接する_tab_は警告しない() {
        let diags = lint(concat!(
            "# t\n\n",
            "```rust tab=\"Rust\"\nfn main() {}\n```\n\n",
            "```ts tab=\"TypeScript\"\nconsole.log(1)\n```\n",
        ));
        assert!(
            diags.iter().all(|d| d.rule.id != "code-block-meta"),
            "{diags:?}"
        );
    }

    #[test]
    fn 制限_1_で_2_階層のディレクトリは警告() {
        let diags = lint_depth("guide/sub/deep.md", Some(1));
        let deep: Vec<_> = diags
            .iter()
            .filter(|d| d.rule.id == "directory-too-deep")
            .collect();
        assert_eq!(deep.len(), 1, "{diags:?}");
        assert!(deep[0].span.is_none(), "ファイル単位の診断なので span なし");
        assert!(
            deep[0].message.contains("2 階層") && deep[0].message.contains("1 階層まで"),
            "{}",
            deep[0].message
        );
    }

    #[test]
    fn 表記ゆれ診断は変換候補を_fix_に持つ() {
        let diags = lint("# t\n\nＷｅｂ１２３ と ﾃﾞｰﾀ。\n");
        let full = diags
            .iter()
            .find(|d| d.rule.id == "fullwidth-alphanumeric")
            .unwrap();
        assert_eq!(full.fix.as_deref(), Some("Web123"));
        let kana = diags
            .iter()
            .find(|d| d.rule.id == "halfwidth-kana")
            .unwrap();
        assert_eq!(kana.fix.as_deref(), Some("データ"));

        let diags = lint_terms("# t\n\nサーバを再起動。\n", &[("サーバー", &["サーバ"])]);
        let term = diags.iter().find(|d| d.rule.id == "term-variant").unwrap();
        assert_eq!(term.fix.as_deref(), Some("サーバー"));
    }

    #[test]
    fn 機械修正できない診断は_fix_なし() {
        let diags = lint("---\ntitle: x\ntags: [a]\n---\n\n# 一つ目\n\n# 二つ目\n\n#### h4\n");
        assert!(!diags.is_empty());
        assert!(diags.iter().all(|d| d.fix.is_none()), "{diags:?}");
    }

    #[test]
    fn 長音ゆれの単独多数派は少数派の_fix_になる() {
        let diags = lint_project_of(&[
            ("a.md", "# A\n\nサーバーを起動。サーバーを停止。\n"),
            ("b.md", "# B\n\nサーバの設定。\n"),
        ]);
        let hit = diags
            .iter()
            .find(|d| d.rule.id == "katakana-choon")
            .unwrap();
        assert_eq!(hit.fix.as_deref(), Some("サーバー"));
    }

    #[test]
    fn 表記ゆれのルールの名前は_hebesu_と同じ() {
        for rule in hebesu::Rule::ALL {
            assert_eq!(super::wording_rule(rule).id, rule.name(), "{rule:?}");
        }
    }

    #[test]
    fn 長音ゆれの同数タイは_fix_なし() {
        let diags = lint_project_of(&[
            ("a.md", "# A\n\nインタフェース。\n"),
            ("b.md", "# B\n\nインターフェース。\n"),
        ]);
        let hits: Vec<_> = diags
            .iter()
            .filter(|d| d.rule.id == "katakana-choon")
            .collect();
        assert_eq!(hits.len(), 2, "{diags:?}");
        assert!(
            hits.iter().all(|d| d.fix.is_none()),
            "正解を決められないので自動修正しない: {hits:?}"
        );
    }

    #[test]
    fn apply_fixes_はマルチバイト本文の正しい位置を置換する() {
        // 同一行に term-variant（マルチバイト）と fullwidth-alphanumeric が混在
        let source = "# t\n\n日本語の前置きがあるサーバを再起動し、Ｘ１も直す。\n";
        let opts = LintOptions {
            terms: [("サーバー".to_string(), vec!["サーバ".to_string()])]
                .into_iter()
                .collect(),
            ..LintOptions::default()
        };
        let diags =
            super::lint_page(&page_from(source), &MarkdownOptions::default(), &opts).unwrap();
        let (fixed, n) = apply_fixes(source, &diags, &MarkdownOptions::default());
        assert_eq!(n, 2, "{diags:?}");
        assert_eq!(
            fixed,
            "# t\n\n日本語の前置きがあるサーバーを再起動し、X1も直す。\n"
        );
    }

    #[test]
    fn apply_fixes_の適用後は再_lint_で_fix_対象が出ない() {
        // 冪等性: 1 回の適用で表記ゆれが収束する
        let source = "# t\n\nＷｅｂ の ﾃﾞｰﾀ をサーバへ。\n";
        let opts = LintOptions {
            terms: [("サーバー".to_string(), vec!["サーバ".to_string()])]
                .into_iter()
                .collect(),
            ..LintOptions::default()
        };
        let diags =
            super::lint_page(&page_from(source), &MarkdownOptions::default(), &opts).unwrap();
        let (fixed, n) = apply_fixes(source, &diags, &MarkdownOptions::default());
        assert_eq!(n, 3, "{diags:?}");
        assert_eq!(fixed, "# t\n\nWeb の データ をサーバーへ。\n");

        let rest =
            super::lint_page(&page_from(&fixed), &MarkdownOptions::default(), &opts).unwrap();
        assert!(rest.iter().all(|d| d.fix.is_none()), "{rest:?}");
    }

    #[test]
    fn 交差する_fix_は先勝ちでスキップされる() {
        let mk = |start_col: usize, end_col: usize, fix: &str| crate::Diagnostic {
            rule: crate::rules::TERM_VARIANT,
            base: DiagBase::Content,
            rel: "x.md".into(),
            span: Some(crate::SourceSpan {
                start_line: 1,
                start_col,
                end_line: 1,
                end_col,
            }),
            message: String::new(),
            fix: Some(fix.to_string()),
        };
        // [3,6) を先に適用（後ろ優先）し、交差する [1,4) はスキップ
        let (fixed, n) = apply_fixes(
            "abcdef",
            &[mk(1, 4, "X"), mk(3, 6, "Y")],
            &MarkdownOptions::default(),
        );
        assert_eq!(n, 1);
        assert_eq!(fixed, "abYf");

        // 同一範囲の重複（term-variant と katakana-choon の二重報告相当）は 1 回だけ
        let (fixed, n) = apply_fixes(
            "abcdef",
            &[mk(2, 5, "Z"), mk(2, 5, "Z")],
            &MarkdownOptions::default(),
        );
        assert_eq!(n, 1);
        assert_eq!(fixed, "aZef");
    }

    fn unrecognized(source: &str) -> Vec<crate::Diagnostic> {
        super::lint_page(
            &page_from(source),
            &MarkdownOptions::default(),
            &LintOptions::default(),
        )
        .unwrap()
        .into_iter()
        .filter(|d| d.rule.id == "frontmatter-unrecognized")
        .collect()
    }

    /// comrak の実際の切り出しで判定する（閉じ忘れ・TOML・区切り線の誤読は error）
    #[test]
    fn frontmatter_のつもりの記述が読まれていなければ_error() {
        for source in [
            "---\ntitle: 閉じ忘れ\norder: 5\n\n本文\n",
            "+++\ntitle = \"x\"\n+++\n\n本文\n",
            "---\n\n# 見出し\n\n---\n\n後半\n",
        ] {
            let diags = unrecognized(source);
            assert_eq!(diags.len(), 1, "{source:?}: {diags:?}");
            assert_eq!(diags[0].severity(), crate::Severity::Error);
            assert_eq!(diags[0].span.unwrap().start_line, 1);
        }
    }

    /// 先頭の区切り線で始まる正常な文書は誤検出せず、fmt も従来どおり整形する
    /// （PR #21 のレビュー指摘の回帰テスト）
    #[test]
    fn 区切り線で始まる文書は誤検出せず_fmt_も整形する() {
        let source = "---\n\n# Introduction\n\n本文です。\n";
        assert!(unrecognized(source).is_empty());
        let formatted = crate::format_document(
            &page_from(source),
            &MarkdownOptions::default(),
            &crate::LintOptions::default(),
        )
        .unwrap();
        assert_ne!(formatted, source, "通常の文書は整形される");
        assert!(formatted.starts_with("-----"), "{formatted:?}");
    }

    /// YAML として正しい frontmatter は、引用符付きキー・フロー形式でも誤検出せず、
    /// fmt も本文を整形する（PR #22 のレビュー指摘の回帰テスト）
    #[test]
    fn 引用符付きキーやフロー形式の_frontmatter_は誤検出せず_fmt_も整形する() {
        for source in [
            "---\n\"title\": Quoted\n---\n\n* 項目\n",
            "---\n{title: Flow, order: 1}\n---\n\n* 項目\n",
        ] {
            assert!(unrecognized(source).is_empty(), "{source:?}");
            let page = page_from(source);
            assert_eq!(
                page.title,
                if source.contains("Flow") {
                    "Flow"
                } else {
                    "Quoted"
                }
            );
            let formatted = crate::format_document(
                &page,
                &MarkdownOptions::default(),
                &crate::LintOptions::default(),
            )
            .unwrap();
            assert!(
                formatted.contains("- 項目"),
                "本文が整形されない: {formatted:?}"
            );
        }
    }

    /// 閉じ忘れのページは fmt が書き換えない（`---` が区切り線の `-----` に変わって
    /// frontmatter だった痕跡が消えるため）
    #[test]
    fn 閉じ忘れのページは_fmt_が書き換えない() {
        let source = "---\ntitle: 閉じ忘れ\norder: 5\n\n本文\n";
        let formatted = crate::format_document(
            &page_from(source),
            &MarkdownOptions::default(),
            &crate::LintOptions::default(),
        )
        .unwrap();
        assert_eq!(formatted, source);
    }

    /// エスケープ・文字参照の後ろでも、位置と自動修正が原文の文字を指す（v0.24 Phase 119。以前は戻した文字列で
    /// 数えていたので、`&lt; 重要なＡＢＣ` が `&lt; 重要CＣ` になっていた）
    #[test]
    fn エスケープと文字参照の後ろのゆれも正しく直す() {
        for prefix in [
            "",
            "\\*",
            "\\*\\*",
            "\\*\\*\\*\\*",
            "&lt;",
            "&amp;",
            "&lt;\\*",
            "\\*&copy;あ&lt;",
        ] {
            for (before, after) in [("ＡＢＣ", "ABC"), ("ｻｰﾊﾞ", "サーバ")] {
                let source = format!("# 題\n\n{prefix} 重要な{before}です。\n");
                let diags = lint(&source);
                assert_eq!(diags.len(), 1, "{source}: {diags:?}");
                let (fixed, n) = apply_fixes(&source, &diags, &MarkdownOptions::default());
                assert_eq!(n, 1, "{source}");
                assert_eq!(fixed, source.replace(before, after));
            }
        }
    }

    /// URL をそのまま文言にしたリンクは検査しない（直すとリンク先が変わる）
    #[test]
    fn 裸の_url_の中は検査しない() {
        assert!(lint("# 題\n\n<https://example.com/ｻｰﾊﾞ>\n").is_empty());
        assert_eq!(lint("# 題\n\n[ｻｰﾊﾞ](https://example.com/)\n").len(), 1);
    }

    /// CR だけの改行が混ざっていても、別の行を書き換えない（PR #161 のレビュー指摘）
    #[test]
    fn 改行コードが混ざった原稿も正しく直す() {
        for nl in ["\r", "\n", "\r\n"] {
            let source = format!("# 題\n\nabc{nl}&amp; ＡＢＣ\n重要な文章です。\n");
            let (fixed, n) = apply_fixes(&source, &lint(&source), &MarkdownOptions::default());
            assert_eq!((fixed, n), (source.replace("ＡＢＣ", "ABC"), 1), "{nl:?}");
        }
    }

    /// hebesu-cli と同じ結果になる（例は hebesu-cli のテストと共有する。PR #161 のレビュー指摘）
    #[test]
    fn hebesu_cli_と共通の例で同じ結果になる() {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../hebesu-cli/tests/markdown");
        let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap();
        let opts = MarkdownOptions::default();
        let options = LintOptions {
            terms: [
                ("サーバー", "サーバ"),
                ("Copyright", "copy"),
                ("アンプ", "amp"),
                ("図", "fig"),
                ("データベース", "ＤＢ"),
            ]
            .map(|(k, v)| (k.to_string(), vec![v.to_string()]))
            .into(),
            ..LintOptions::default()
        };
        let wording = [
            "fullwidth-alphanumeric",
            "halfwidth-kana",
            "katakana-choon",
            "term-variant",
        ];
        let find = |source: &str| -> Vec<crate::Diagnostic> {
            let page = page_from(source);
            let mut diags = super::lint_page(&page, &opts, &options).unwrap();
            diags.extend(super::lint_project(&[page], &opts).unwrap());
            diags.retain(|d| wording.contains(&d.rule.id));
            diags
        };
        let mut checked = 0;
        for entry in std::fs::read_dir(&dir).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            let Some(name) = name.strip_suffix(".report.txt") else {
                continue;
            };
            let source = read(&format!("{name}.md"));
            let diags = find(&source);
            let report: Vec<String> = diags
                .iter()
                .map(|d| {
                    let fix = d.fix.as_deref().unwrap_or("-");
                    format!("{} {} {fix}", d.span.unwrap().start_line, d.rule.id)
                })
                .collect();
            let expected = read(&format!("{name}.report.txt"));
            assert_eq!(report, expected.lines().collect::<Vec<_>>(), "{name}");
            let mut fixed = source;
            loop {
                let (next, n) = apply_fixes(&fixed, &find(&fixed), &MarkdownOptions::default());
                fixed = next;
                if n == 0 {
                    break;
                }
            }
            assert_eq!(fixed, read(&format!("{name}.fixed.md")), "{name}");
            checked += 1;
        }
        assert!(checked >= 5, "例が見つからない");
    }

    /// 図表のキャプションの種別とラベルを保つ（PR #161 のレビュー指摘。`リスト:` を直すとキャプションでなくなり、
    /// `[](#lst:sample)` が切れていた）
    #[test]
    fn キャプションの種別を表す語は直さない() {
        let options = LintOptions {
            terms: [("一覧".to_string(), vec!["リスト".to_string()])].into(),
            ..LintOptions::default()
        };
        let opts = MarkdownOptions::default();
        let source = "# 題\n\nリスト: 例 {#lst:sample}\n\n詳しくは [](#lst:sample) のリスト。\n";
        let diags = super::lint_page(&page_from(source), &opts, &options).unwrap();
        assert_eq!(diags.len(), 2, "{diags:?}");
        let (fixed, n) = apply_fixes(source, &diags, &opts);
        assert_eq!((fixed, n), (source.replace("のリスト", "の一覧"), 1));
    }
}
