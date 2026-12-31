//! comrak を使うのはこのモジュールの配下だけ（外部へは型を漏らさない）。
//!
//! - パス1: [`extract_meta`] — frontmatter / 先頭 h1 / TOC（全見出し）を抽出
//! - パス2: [`render_body_html`] — コードブロック差し替え・URL 書き換え・記法ごとの
//!   組み替えを AST 上で行ってから HTML 化。記法ごとの組み替えは各記法のモジュール
//!   （`fragment` / `tabs` / `collapse` / `glossary`）にあり、適用の順序だけを
//!   `render_body_html` が決める。組み替えで足すノードは [`new_node`] /
//!   [`new_html_block`] / [`replace_with_html`] で作る
//!
//! ⚠️ アンカー ID の同期: HTML 化時の見出し id は `heading.rs` の
//! `PermalinkHeadings`（comrak の HeadingAdapter）が comrak の header_ids と同じ入力・
//! 同じ `Anchorizer` で採番する。TOC 側も**全見出しを文書順で**採番することで
//! 重複サフィックス（`-1` 等）を一致させている。片方だけ見出しを飛ばすとずれる。

pub(crate) mod collapse;
pub(crate) mod crossref;
pub(crate) mod fence;
pub(crate) mod fragment;
pub(crate) mod glossary;
mod heading;
mod reading;
pub(crate) mod suppress_comment;
pub(crate) mod tabs;

/// 属性・テキストへ埋める文字列の HTML エスケープ。
/// 本文 HTML を組み立てる collapse / crossref / tabs / glossary が共有する
/// （同じ規則を複数実装するとエスケープ漏れが片方だけ起きる）。
///
/// setoka-render が使う `amanatsu::escape_html` と同じ中身の写し（setoka-core は amanatsu に
/// 依存しない）。2 つが同じ結果を返すことは setoka-render のテストが確かめるので、片方だけ
/// 変えない（そのテストのためだけに公開している）
#[doc(hidden)]
pub fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use comrak::nodes::{Ast, AstNode, LineColumn, NodeHtmlBlock, NodeValue};
use comrak::{
    Anchorizer, Arena, Options, format_commonmark, format_html, format_html_with_plugins,
    parse_document,
};

use crate::MarkdownOptions;
use crate::error::{CoreError, FrontmatterProblem};
use crate::frontmatter::{looks_like_misread_thematic_break, parse_frontmatter};
use crate::include::FileDeps;
use crate::markdown::fence::parse_fence_info;
use crate::model::{
    CrossrefLabel, Frontmatter, Page, PlainSection, ReadingStats, SourceSpan, TocEntry,
};
use crate::traits::{CodeBlockRenderer, UrlRewriter};

/// 本文の組み替えで足すノードを arena に作る（組み替えはノードをすべてここか
/// [`new_html_block`] で作る）。`start` は組み替え元のノードの開始位置
pub(crate) fn new_node<'a>(
    arena: &'a Arena<'a>,
    value: NodeValue,
    start: LineColumn,
) -> &'a AstNode<'a> {
    arena.alloc(AstNode::new(std::cell::RefCell::new(Ast::new(
        value, start,
    ))))
}

/// 生の HTML をそのまま出すブロックを arena に作る
pub(crate) fn new_html_block<'a>(
    arena: &'a Arena<'a>,
    html: String,
    start: LineColumn,
) -> &'a AstNode<'a> {
    new_node(arena, html_block(html), start)
}

/// ノードをその場で生の HTML のブロックへ差し替える。
/// 子（段落のインライン群）は HtmlBlock に持たせられない（持たせると comrak が
/// `InvalidChildType` で panic する）ので先に切り離す。CodeBlock は元から子を持たない
pub(crate) fn replace_with_html(node: &AstNode<'_>, html: String) {
    while let Some(child) = node.first_child() {
        child.detach();
    }
    node.data.borrow_mut().value = html_block(html);
}

fn html_block(literal: String) -> NodeValue {
    // comrak 1.x で構造体は `#[non_exhaustive]` になったので `new` で作る（`new` の種別は 0。0.59 までと同じ 6 にする）
    let mut block = NodeHtmlBlock::new(literal);
    block.block_type = 6;
    NodeValue::HtmlBlock(block)
}

/// comrak のオプションを組み立てる（凍結: GFM 拡張＋YAML frontmatter＋header_ids）。
///
/// - AST ノードの sourcepos は常に記録されるため `render.sourcepos` は不要
///   （HTML に `data-sourcepos` 属性を撒かない）
/// - `render.unsafe_ = true` はコードブロック差し替え（HtmlBlock の素通し）と
///   著者の生 HTML のため。docs は信頼できる入力という前提
fn comrak_options(opts: &MarkdownOptions) -> Options<'static> {
    let mut options = Options::default();
    if opts.gfm {
        options.extension.table = true;
        options.extension.strikethrough = true;
        options.extension.autolink = true;
        options.extension.tasklist = true;
        options.extension.alerts = true; // > [!NOTE] 等の Admonition（GitHub 互換 5 種）
        options.extension.footnotes = true; // [^name] 脚注
    }
    if opts.math {
        options.extension.math_dollars = true; // $...$ / $$...$$（通貨 $100 等は弾かれる）
        options.extension.math_code = true; // $`...`$（```math フェンスは CodeBlock のまま）
        // 拡張 `math_dollars_block`（comrak 1.x）は使わない。`$$x + y` の次の行の `$$` をブロック数式の
        // 開始として読み、後ろの本文を巻き込む（v0.23 Phase 111。PR #134 のレビュー指摘）
    }
    options.extension.front_matter_delimiter = Some("---".to_string());
    options.extension.header_id_prefix = Some(String::new());
    // 日本語の約物に隣接した強調（`**この文は重要です。**但し…`）。CommonMark の
    // flanking 規則では閉じ `**` が「約物に前置・非約物に後続」だと成立せず、
    // `**「重要」**です` のような日本語で頻出する形が素通しになる
    options.extension.cjk_friendly_emphasis = true;
    // 定義リスト（`用語` → 空行 → `: 説明` → <dl>/<dt>/<dd>）。
    // format_commonmark も対応しているので `setoka fmt` の往復が成立する
    options.extension.description_lists = true;
    options.render.r#unsafe = true;
    options
}

/// fmt / normalize / linkcheck 用: 脚注定義を**ソース位置のまま**温存する。
///
/// comrak は既定でパース終端に「参照済み定義を文書末尾へ移動・未参照定義を削除」
/// する（process_footnotes）。fmt のバイト尊重方針と衝突するため、整形・正規化・
/// リンク検査は定義を動かさないこのオプションでパースする。
///
/// ⚠️ HTML レンダに使ってはならない: `<section class="footnotes">` ラッパが
/// 最初の定義位置で 1 回しか開かれず HTML が壊れる。
/// ⚠️ `extract_meta` にも使わない: 見出しのアンカー採番順が render とずれる
fn comrak_options_keep_footnotes(opts: &MarkdownOptions) -> Options<'static> {
    let mut options = comrak_options(opts);
    options.parse.leave_footnote_definitions = true;
    options
}

/// パス1 の結果
pub(crate) struct ExtractedMeta {
    pub frontmatter: Frontmatter,
    pub first_h1: Option<String>,
    pub toc: Vec<TocEntry>,
    pub labels: Vec<CrossrefLabel>,
}

/// frontmatter・先頭 h1・TOC（h1〜h6 全見出し＋アンカー ID）を抽出する
pub(crate) fn extract_meta(
    source: &str,
    opts: &MarkdownOptions,
    src_path: &Path,
) -> Result<ExtractedMeta, CoreError> {
    let arena = Arena::new();
    let options = comrak_options(opts);
    let root = parse_document(&arena, source, &options);

    let mut frontmatter = Frontmatter::default();
    let mut first_h1 = None;
    let mut toc = Vec::new();
    let mut labels = Vec::new();
    // HTML 化時の header_ids 拡張と同じ採番になるよう、全見出しを文書順で anchorize
    let mut anchorizer = Anchorizer::new();
    // 図表キャプションの採番（render_body_html 側と同じ文書順・同じ規則で回す）
    let mut numbering = crossref::Numbering::default();

    for node in root.descendants() {
        let data = node.data.borrow();
        match &data.value {
            NodeValue::Paragraph => {
                // キャプション行（`Figure: 説明 {#fig:label}`）。ラベルなしでも採番する
                if let Some(caption) = crossref::parse_caption(&collect_text(node)) {
                    let number = numbering.next(caption.kind);
                    if let Some(id) = caption.label {
                        labels.push(CrossrefLabel {
                            id,
                            kind: caption.kind,
                            number,
                            text: caption.text,
                            span: span_of(&data.sourcepos),
                        });
                    }
                }
            }
            NodeValue::FrontMatter(raw) => {
                frontmatter = parse_frontmatter(raw).map_err(|problems| {
                    let misread = looks_like_misread_thematic_break(raw);
                    let problems = problems
                        .into_iter()
                        .map(|p| {
                            // raw はファイルの 1 行目から始まるので、raw の中の位置 = ファイル上の位置
                            let (line, col) = shikuwasa::line_col(raw, p.offset);
                            FrontmatterProblem {
                                path: src_path.to_path_buf(),
                                line,
                                col,
                                message: if misread {
                                    format!(
                                        "{}（先頭の `---` を区切り線のつもりで書いた場合は、後ろの `---` までが frontmatter として読まれています。先頭の区切り線は `***` で書いてください）",
                                        p.message
                                    )
                                } else {
                                    p.message
                                },
                            }
                        })
                        .collect();
                    CoreError::Frontmatter { problems }
                })?;
            }
            NodeValue::Heading(heading) => {
                let text = collect_text(node);
                let id = anchorizer.anchorize(&text);
                if heading.level == 1 && first_h1.is_none() {
                    first_h1 = Some(text.clone());
                }
                toc.push(TocEntry {
                    level: heading.level,
                    id,
                    text,
                    span: span_of(&data.sourcepos),
                });
            }
            _ => {}
        }
    }

    Ok(ExtractedMeta {
        frontmatter,
        first_h1,
        toc,
        labels,
    })
}

/// `format_commonmark` が正規化してしまう setoka 独自記法を、書き手が書いた形へ戻す。
///
/// comrak は `#` を無条件にエスケープし（`{#fig:x}` → `{\#fig:x}`）、Admonition の
/// タイトルは必ず 1 つ空白を空けて書く（`[!NOTE]-` → `[!NOTE] -`）。どちらも
/// 解釈は変わらないが原稿の見た目が変わるため、**行末のラベルと Admonition の
/// マーカーだけ**を対象に元の形へ復元する（他の `#` エスケープは触らない）。
///
/// 抑制コメント（`<!-- setoka-lint-… -->`）の直後には comrak が必ず空行を挿入する
/// （HtmlBlock 後の blankline）ため、その空行を落として**密着形を正規形**にする。
/// 照合（suppress.rs）は「空行を飛ばした次の内容行」で行うので、
/// どちらの形でも抑制の意味は変わらない = 見た目だけの復元。
/// リストと定義リストの中では落とさない（空行の有無で項目の段落 `<p>` の有無が変わる。v0.24 Phase 120）。
///
/// 空のチェック項目（`- [ ]`）の後ろの空行は comrak が落とし、次の段落が項目に入ってしまうので足す。
/// コードブロックと複数行の生 HTML の中は触らない（どちらも v0.24 Phase 120）
fn restore_setoka_syntax(body: String, opts: &MarkdownOptions) -> String {
    if !body.contains("[ ] \n")
        && !body.contains("[x] \n")
        && !body.contains("[X] \n")
        && !body.contains("{\\#")
        && !body.contains("] -")
        && !body.contains("] +")
        && !body.contains("setoka-lint-")
    {
        return body;
    }
    let verbatim = verbatim_lines(&body, opts);
    let lines: Vec<&str> = body.split_inclusive('\n').collect();
    let mut out = String::with_capacity(body.len());
    let mut i = 0;
    while i < lines.len() {
        if verbatim.contains(&(i + 1)) {
            out.push_str(lines[i]);
            i += 1;
            continue;
        }
        let (text, newline) = match lines[i].strip_suffix('\n') {
            Some(text) => (text, "\n"),
            None => (lines[i], ""),
        };
        out.push_str(&restore_line(text));
        out.push_str(newline);
        if let Some(blank) = lines
            .get(i + 1)
            .and_then(|next| blank_after_task(text, next))
        {
            out.push_str(blank);
            out.push('\n');
        }
        // 抑制コメント直後の挿入空行を落とす（次が内容行のときだけ = 文末や
        // 連続空行は触らない）。tight リスト内は comrak が空行を入れないため
        // 条件が成立せず、何もしない
        if suppress_comment::is_suppress_comment_line(text)
            && text.trim_start_matches("> ").starts_with("<!--")
            && i + 2 < lines.len()
            && suppress_comment::is_content_blank(lines[i + 1])
            && !suppress_comment::is_content_blank(lines[i + 2])
        {
            i += 1;
        }
        i += 1;
    }
    out
}

/// 空のチェック項目（`- [ ] `）の行の後ろに、項目に入らない行が空行なしで続くとき、間に入れる空行
/// （引用の中では `>`）。続きが項目の中身（字下げ）か次の項目なら `None`
fn blank_after_task<'a>(line: &'a str, next: &str) -> Option<&'a str> {
    /// リストの記号（`- `・`1. `・`1) `）を外す
    fn item(text: &str) -> Option<&str> {
        let text = text.trim_start_matches(' ');
        let rest = text.trim_start_matches(|c: char| c.is_ascii_digit());
        match rest.len() < text.len() {
            true => rest.strip_prefix(". ").or(rest.strip_prefix(") ")),
            false => rest.strip_prefix("- "),
        }
    }
    let indent = |text: &str| text.len() - text.trim_start_matches(' ').len();
    let quoted = line.len() - line.trim_start_matches(['>', ' ']).len();
    let (quote, line) = line.split_at(line[..quoted].rfind('>').map_or(0, |at| at + 1));
    let next = next.strip_prefix(quote)?;
    let empty_task = matches!(item(line)?, "[ ] " | "[x] " | "[X] ");
    (empty_task
        && !next.trim_ascii().is_empty()
        && indent(next) <= indent(line)
        && item(next).is_none())
    .then_some(quote)
}

/// コードブロックと、複数行の生 HTML の行（1 始まり）
fn verbatim_lines(source: &str, opts: &MarkdownOptions) -> BTreeSet<usize> {
    let arena = Arena::new();
    let root = parse_document(&arena, source, &comrak_options_keep_footnotes(opts));
    let mut out = BTreeSet::new();
    for node in root.descendants() {
        let data = node.data.borrow();
        let (start, end) = (data.sourcepos.start.line, data.sourcepos.end.line);
        if matches!(data.value, NodeValue::CodeBlock(_))
            || matches!(data.value, NodeValue::HtmlBlock(_)) && end > start
        {
            out.extend(start..=end);
        }
    }
    out
}

/// 1 行ぶんの復元（キャプション行のラベルと Admonition の折りたたみマーカー）
fn restore_line(text: &str) -> String {
    // キャプション行の末尾ラベル: `... {\#fig:x}` → `... {#fig:x}`
    // （行末が `{\#…}` で、中身に空白を含まないものだけ）
    if let Some(head) = text.strip_suffix('}')
        && let Some((before, label)) = head.rsplit_once("{\\#")
        && !label.is_empty()
        && !label.contains(char::is_whitespace)
        && crossref::parse_caption(before.trim_start_matches(['>', ' '])).is_some()
    {
        return format!("{before}{{#{label}}}");
    }
    // Admonition の折りたたみマーカー: `> [!NOTE] - 題` → `> [!NOTE]- 題`
    if let Some(marker_at) = text.find("] ") {
        let (head, rest) = text.split_at(marker_at);
        if head.trim_start().starts_with("> [!") || head.trim_start().starts_with("[!") {
            let after = &rest[2..];
            if let Some(marker) = after.chars().next()
                && (marker == '-' || marker == '+')
            {
                return format!("{head}]{after}");
            }
        }
    }
    text.to_string()
}

/// 本文を HTML 化する（コードブロック差し替え・URL 書き換えつき）
/// [`render_body_html`] の結果
pub struct RenderedBody {
    /// 本文 HTML
    pub html: String,
    /// Markdown 断片（` ```include `）で読んだファイル。コード引用と API 仕様で読んだファイルは
    /// setoka-render の描画（`PageCodeRenderer::file_deps`）が記録するので、本文をキャッシュする側は
    /// 2 つを合わせて見る
    pub file_deps: FileDeps,
    /// 本文の分量（読了時間・文字数）。Markdown 断片を展開した後の本文で数える
    /// （本文と一緒にキャッシュし、断片が変われば本文ごと作り直すので、参照先だけの編集でも数え直る）
    pub reading: ReadingStats,
}

pub(crate) fn render_body_html(
    page: &Page,
    opts: &MarkdownOptions,
    code: &dyn CodeBlockRenderer,
    urls: &dyn UrlRewriter,
    project_root: Option<&Path>,
) -> Result<RenderedBody, CoreError> {
    let arena = Arena::new();
    let options = comrak_options(opts);
    let root = parse_document(&arena, &page.source, &options);

    // ⚠️ 適用の順序はここで決める（記法をまたぐ制約があるので、各記法のモジュールへは
    // 分けない）。どの適用も、木の構造を変えるときは走査で対象を集めてから変える
    // （descendants() のイテレート中に変えると comrak が "tree modified during iteration"
    // で panic する）

    // 1. タブの成員: 断片を展開する**前**の木で判定する。lint（extract_fence_meta）も
    //    原文の木で同じ判定をするので、空の断片を展開してもグループの判定が lint とずれない
    let tab_members = tabs::collect_members(root, opts);

    // 2. 断片の展開。展開した中身はこの後の適用（URL 書き換え・断片の中のコードの
    //    ハイライト・折りたたみ）を本文と同じ経路で通る
    let mut file_deps = FileDeps::default();
    fragment::expand_all(&arena, root, &options, project_root, &mut file_deps);

    // 3. 本文の分量: 断片を展開した後（取り込んだ文章も数える）で、かつコードブロック・
    //    キャプション等を HtmlBlock へ差し替える前（差し替えると文章のノードが消える。
    //    コードブロックは元から数えない）
    let reading = reading::count(root);

    // 4. コードブロック・キャプション行の差し替え、空テキストのラベル参照の補完、
    //    リンク・画像の URL 書き換え（1 回の走査で集める）
    // 相互参照の解決表（`#fig:deps` → 「図 1」）。ラベルはメタ抽出時に
    // 同じ規則で採番済みなので、ここでは引くだけ
    let labels: std::collections::HashMap<&str, &CrossrefLabel> =
        page.labels.iter().map(|l| (l.id.as_str(), l)).collect();
    // サイト通し番号では先行ページまでの個数から採番を続ける（page.crossref_offset）
    let mut numbering = page.crossref_offset;
    let mut block_replacements = Vec::new();
    let mut ref_fills = Vec::new();
    for node in root.descendants() {
        // コードブロック → フックが返した HTML（HtmlBlock）へ差し替え
        let replacement = {
            let data = node.data.borrow();
            match &data.value {
                NodeValue::CodeBlock(cb) => {
                    let (lang, meta) = parse_fence_info(&cb.info);
                    code.render(lang, &meta, &cb.literal)
                }
                // キャプション行 → 採番済みキャプション（アンカー付き）へ
                NodeValue::Paragraph => crossref::parse_caption(&collect_text(node))
                    .map(|caption| crossref::render_caption(&caption, &mut numbering)),
                _ => None,
            }
        };
        if let Some(html) = replacement {
            block_replacements.push((node, html));
            continue;
        }

        // 空テキストのラベル参照リンク `[](#fig:deps)` → 「図 1」を補完する
        // （テキストがある `[この図](#fig:deps)` はそのまま = 著者の指定を尊重）
        let fill_text = {
            let data = node.data.borrow();
            match &data.value {
                NodeValue::Link(link) if node.first_child().is_none() => link
                    .url
                    .strip_prefix('#')
                    .and_then(|frag| labels.get(frag))
                    .map(|label| format!("{} {}", label.kind.label(), label.number)),
                _ => None,
            }
        };
        if let Some(text) = fill_text {
            ref_fills.push((node, text));
        }

        // リンク・画像の URL 書き換え（値の変更だけなので走査中で安全）
        let mut data = node.data.borrow_mut();
        if let NodeValue::Link(link) | NodeValue::Image(link) = &mut data.value
            && let Some(rewritten) = urls.rewrite(page, &link.url)
        {
            link.url = rewritten;
        }
    }
    for (node, html) in block_replacements {
        replace_with_html(node, html);
    }
    for (node, text) in ref_fills {
        let start = node.data.borrow().sourcepos.start;
        node.append(new_node(&arena, NodeValue::Text(text.into()), start));
    }

    // 5. タブ: 1 で集めた成員のうち隣り合うものを 1 つのグループにまとめる
    //    （成員のコードブロックは、フックが HTML を返していれば 4 で HtmlBlock に差し替わって
    //    いる。どちらでもノードは同じなので、隣り合いの判定は変わらない）
    tabs::group(&arena, &tab_members);

    // 6. 折りたたみ Admonition（`> [!NOTE]- タイトル`）を <details> へ組み替える
    collapse::expand_all(&arena, root);

    // 7. 用語集の略語（ページ内初出を <abbr title> で包む）。
    //
    // ⚠️ **必ず 1〜6 の後**に行う。この時点でコードブロックと図表キャプション段落は
    // HtmlBlock へ差し替わっているため、`parse_caption` の再実装なしに除外が成立する
    // （キャプションで置換すると collect_text が HtmlInline を落とし、アンカー ID が
    // extract_meta / 本文 HTML / extract_plain_sections の 3 経路でずれる）。
    // 1〜6 はいずれも兄弟順を保つので、ここでの再帰順 = 文書順 = 初出の順になる。
    // 用語集ページ自身は置換しない（説明文の中で自分の用語が光るのは無意味）。
    // 検索結果ページ等の他の合成ページは対象のまま（本文がほぼ無いので実質無影響）
    if page.generated() != Some(crate::model::GeneratedKind::Glossary) {
        glossary::insert_abbr(&arena, root, &opts.glossary);
    }

    // 見出しは HeadingAdapter で描く（id を見出し自身に・パーマリンクを末尾に
    // aria-label 付きで。採番は comrak の header_ids と同じ = heading.rs）
    let headings = heading::PermalinkHeadings::new();
    let mut plugins = comrak::options::Plugins::default();
    plugins.render.heading_adapter = Some(&headings);
    let mut out = String::new();
    format_html_with_plugins(root, &options, &mut out, &plugins)?;
    Ok(RenderedBody {
        html: out,
        file_deps,
        reading,
    })
}

/// 本文を正規化 Markdown として出力する（frontmatter は含めない）。
///
/// comrak の `format_commonmark` による正規化（見出し ATX 化・箇条書き `-` 統一・
/// 裸 URL の `<url>` 化等）。llms-full.txt と将来の `setoka fmt`（Phase 6）の共通基盤。
///
/// ⚠️ `render_body_html` 後の AST（コードブロックが HtmlBlock 化済み）を
/// 流用しないこと。必ず新規パースした AST に対して行う
pub(crate) fn normalize_markdown(
    source: &str,
    opts: &MarkdownOptions,
) -> Result<String, CoreError> {
    let arena = Arena::new();
    // 脚注定義の位置・未参照定義を温存する（llms-full は原文に忠実な正規形を出す）
    let options = comrak_options_keep_footnotes(opts);
    let root = parse_document(&arena, source, &options);

    // format_commonmark は FrontMatter ノードを（区切り行込みの生テキストごと）
    // 再出力するため、AST から外す。FrontMatter は常に Document の第一子
    if let Some(first) = root.first_child()
        && matches!(first.data.borrow().value, NodeValue::FrontMatter(_))
    {
        first.detach();
    }

    let mut out = String::new();
    format_commonmark(root, &options, &mut out)?;
    Ok(out)
}

/// 本文中のリンク・画像参照（linkcheck 用）
pub(crate) struct LinkRef {
    pub url: String,
    pub is_image: bool,
    pub span: SourceSpan,
}

/// 本文中のリンク・画像の URL を sourcepos 付きで列挙する（`setoka check` 用）。
/// autolink（GFM）もリンクとして現れる
pub(crate) fn extract_link_refs(source: &str, opts: &MarkdownOptions) -> Vec<LinkRef> {
    let arena = Arena::new();
    // 既定オプションだと未参照の脚注定義が AST から消え、その中の壊れリンクが
    // 検査をすり抜ける。fmt が未参照定義を温存する以上、検査も同じ AST を見る
    let options = comrak_options_keep_footnotes(opts);
    let root = parse_document(&arena, source, &options);

    let mut refs = Vec::new();
    for node in root.descendants() {
        let data = node.data.borrow();
        let (url, is_image) = match &data.value {
            NodeValue::Link(link) => (link.url.clone(), false),
            NodeValue::Image(link) => (link.url.clone(), true),
            _ => continue,
        };
        refs.push(LinkRef {
            url,
            is_image,
            span: span_of(&data.sourcepos),
        });
    }
    refs
}

/// 本文のテキストノードを span 付きで列挙する（用語 lint 用）。
/// コードブロック・インラインコード・HTML・数式・リンク URL は Text ノードに
/// ならないため対象外になる（見出し・リンクラベル・強調中のテキストは含む）。URL をそのまま文言にした
/// リンク（`<https://…>`・`<tel:…>` と裸の URL）も除く。
///
/// 返す文字列は**原文のまま**（エスケープや文字参照を戻さない）。戻した文字列で検査すると、その後ろの位置が
/// 原文とずれ、`lint --fix` が別の文字を書き換える（`&lt; 重要なＡＢＣ` が `&lt; 重要CＣ` になっていた。
/// v0.24 Phase 119）。文字参照そのもの・ラベル（`{#fig:x}`）・`file:///…` などの URL は除く。
///
/// hebesu-cli の `text.rs` と同じ規則にする（`crates/hebesu-cli/tests/markdown/` の例を両方のテストが読む）
pub(crate) fn extract_text_spans(source: &str, opts: &MarkdownOptions) -> Vec<TextSegment> {
    let arena = Arena::new();
    let root = parse_document(&arena, source, &comrak_options(opts));
    let lines = line_starts(source);
    let urls = url_ranges(source, &decorated(root, source, &lines));
    text_spans(root, source, &lines, &urls)
}

/// `root` の下の、検査する文章（[`extract_text_spans`]）
fn text_spans<'a>(
    root: &'a AstNode<'a>,
    source: &str,
    lines: &[usize],
    urls: &[std::ops::Range<usize>],
) -> Vec<TextSegment> {
    let mut out = Vec::new();
    for node in root.descendants() {
        let data = node.data.borrow();
        if let NodeValue::Text(text) = &data.value
            && let Some(range) = text_range(text, &data.sourcepos, source, lines)
            && !in_autolink(node, source, lines)
        {
            let line = data.sourcepos.start.line;
            let base = lines[line - 1];
            let ranges = prose_ranges(source, range, urls);
            out.extend(ranges.into_iter().map(|r| TextSegment {
                span: SourceSpan {
                    start_line: line,
                    start_col: r.start - base + 1,
                    end_line: line,
                    end_col: r.end - base,
                },
                text: source[r].to_string(),
            }));
        }
    }
    out
}

/// 検査する文章 1 つ（[`extract_text_spans`]）
pub(crate) struct TextSegment {
    pub text: String,
    pub span: SourceSpan,
}

/// 原稿の構造と、その中の文章。自動修正の前後で比べ、違えばその修正を当てない。
///
/// 全角を半角にすると、強調が消える（`**100%**ＡＢＣ`）・リストやリンクや HTML のタグになる（`１. 概要`・`[Ａ]`・
/// `<Ｔ>`）・リンクの定義との対応が切れる（`[ＡＢＣ]`）など、書き方ごとに違う壊れ方をする。書き方を 1 つずつ
/// 除くと漏れるので、直した結果を解析して確かめる。文章の中身も比べるのは、リンクや強調の数が同じまま別の文字へ移る
/// （`[Ａ] と [Ｂ]` で、リンクが前から後ろへ移る）ことがあるため（PR #161 のレビュー指摘）
///
/// hebesu-cli の `text.rs` と同じ規則にする。setoka だけの書き方の図表のキャプション（`Figure: 説明 {#fig:x}`）は、
/// ここだけで見る（`リスト:` を辞書で直すとキャプションでなくなり、参照が切れる）
pub(crate) struct Outline {
    pieces: Vec<Piece>,
}

enum Piece {
    /// 構造（文章のほか）
    Fixed(String),
    /// 文章の、原文での範囲と中身
    Text(std::ops::Range<usize>, String),
}

impl Outline {
    /// `edits`（文章に当てる予定の置き換え。後ろから順・重ならない）を当てた後の姿。直す前の原稿に予定の
    /// 置き換えを渡したものと、直した原稿に何も渡さないものが同じなら、構造は変わらず、文章も同じ場所にある
    pub(crate) fn with(&self, edits: &[(std::ops::Range<usize>, &str)]) -> String {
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

    /// `linked` は、ほかのページ（と自分自身への相対リンク）が指す、このページのアンカー
    pub(crate) fn new(source: &str, opts: &MarkdownOptions, linked: &BTreeSet<String>) -> Self {
        let arena = Arena::new();
        let root = parse_document(&arena, source, &comrak_options(opts));
        let lines = line_starts(source);
        let mut pieces = Vec::new();
        let mut in_text = false;
        // 文字参照とエスケープの数。`&ａｍｐ;` が文字参照になる・`\(` の `(` だけが置き換わる、を見つける
        let (mut references, mut escapes) = (0, 0);
        // 見出しのアンカーと、ページの中へのリンク。見出しを直すとアンカーが変わり、リンクが切れる
        let mut anchorizer = Anchorizer::new();
        let (mut anchors, mut fragments) = (Vec::new(), Vec::from_iter(linked.iter().cloned()));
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
                        anchors.push(anchorizer.anchorize(&collect_text(node)))
                    }
                    NodeValue::Link(link) => {
                        if let crate::urlpath::LinkTarget::Fragment(fragment) =
                            crate::urlpath::classify_link(&link.url)
                        {
                            fragments.push(crate::urlpath::percent_decode(fragment));
                        }
                    }
                    NodeValue::Paragraph => {
                        if let Some(caption) = crossref::parse_caption(&collect_text(node)) {
                            pieces.push(Piece::Fixed(format!(
                                "{:?} {:?}\n",
                                caption.kind, caption.label
                            )));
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

/// テキストノードの、原文での範囲。
///
/// ノードの文字列は、エスケープ（`\*`）や文字参照（`&amp;`）を戻した後のもので、原文と長さが違うことがある。
/// 位置と自動修正が狂わないよう、検査には原文の範囲をそのまま使う
fn text_range(
    text: &str,
    pos: &comrak::nodes::Sourcepos,
    source: &str,
    lines: &[usize],
) -> Option<std::ops::Range<usize>> {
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
        let label = collect_text(link);
        ["http://", "mailto:"]
            .iter()
            .any(|scheme| to.url.strip_prefix(scheme) == Some(&label))
            || to.url == label && label.contains(':')
            || byte_range(&data.sourcepos, lines)
                .and_then(|r| source.get(r))
                .is_none_or(|raw| !raw.starts_with('['))
    })
}

fn byte_range(pos: &comrak::nodes::Sourcepos, lines: &[usize]) -> Option<std::ops::Range<usize>> {
    let start = lines.get(pos.start.line.checked_sub(1)?)? + pos.start.column.checked_sub(1)?;
    let end = lines.get(pos.end.line.checked_sub(1)?)? + pos.end.column;
    (start <= end).then_some(start..end)
}

/// 原文の `range` から、文字参照（`&amp;`・`&#12469;`）・ラベル（`{#fig:x}`）・URL（`urls`）を除いた範囲
fn prose_ranges(
    source: &str,
    range: std::ops::Range<usize>,
    urls: &[std::ops::Range<usize>],
) -> Vec<std::ops::Range<usize>> {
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
fn decorated<'a>(
    root: &'a AstNode<'a>,
    source: &str,
    lines: &[usize],
) -> std::collections::BTreeMap<usize, usize> {
    let mut out = std::collections::BTreeMap::new();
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
fn url_ranges(
    source: &str,
    decorated: &std::collections::BTreeMap<usize, usize>,
) -> Vec<std::ops::Range<usize>> {
    let mut out: Vec<std::ops::Range<usize>> = Vec::new();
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
pub(crate) fn line_starts(source: &str) -> Vec<usize> {
    let bytes = source.as_bytes();
    let ends = bytes
        .iter()
        .enumerate()
        .filter(|&(i, &b)| b == b'\n' || (b == b'\r' && bytes.get(i + 1) != Some(&b'\n')));
    std::iter::once(0).chain(ends.map(|(i, _)| i + 1)).collect()
}

/// 抑制コメント 1 件（分類とソース上の位置）
pub(crate) struct SuppressComment {
    pub kind: suppress_comment::SuppressCommentKind,
    /// コメント自身の span（invalid / unused の報告位置）
    pub span: SourceSpan,
    /// 対象の行（1 始まり）= 空行とほかの抑制コメントの行を飛ばした、次の内容行。
    ///
    /// 整形が足す行も飛ばす（v0.24 Phase 120）: 脚注の定義の先頭だけの行（`[^1]: 本文` は、整形で本文が次の行に
    /// 移る）と、記号の違うリストを分ける `<!-- end list -->`。どちらも構文木で見分ける（文字の並びで見分けると、
    /// 脚注が無効なときの文章やコードブロックの中まで飛ばす。PR #163 のレビュー指摘）
    pub target_line: Option<usize>,
}

/// 行単位の抑制コメント（`<!-- setoka-lint-… -->`）を文書順に列挙する（`suppress.rs` 用）。
///
/// `comrak_options` を使う（keep_footnotes 版ではない）: 照合相手の診断を作る
/// [`extract_text_spans`] / [`extract_fence_meta`] と同じ AST 族に揃える。
/// keep_footnotes が救う「未参照の脚注定義」の中は lint 診断が出ない場所なので、
/// 抑制コメントを拾っても対象がない。
///
/// コードブロック・インラインコード内は comrak が HtmlBlock にしないため
/// 構造的に対象外（docs に記法例をフェンスで安全に書ける根拠）
pub(crate) fn extract_suppress_comments(
    source: &str,
    opts: &MarkdownOptions,
) -> Vec<SuppressComment> {
    let arena = Arena::new();
    suppress_comments(
        parse_document(&arena, source, &comrak_options(opts)),
        source,
    )
}

fn suppress_comments<'a>(root: &'a AstNode<'a>, source: &str) -> Vec<SuppressComment> {
    use suppress_comment::SuppressCommentKind;

    let mut out = Vec::new();
    // 対象にしない行
    let mut skipped = BTreeSet::new();
    for node in root.descendants() {
        let data = node.data.borrow();
        match &data.value {
            NodeValue::FootnoteDefinition(_) => {
                let head = data.sourcepos.start.line;
                if node
                    .first_child()
                    .is_some_and(|body| body.data.borrow().sourcepos.start.line > head)
                {
                    skipped.insert(head);
                }
            }
            NodeValue::HtmlBlock(nhb) if nhb.literal.trim_ascii() == "<!-- end list -->" => {
                skipped.insert(data.sourcepos.start.line);
            }
            NodeValue::HtmlBlock(nhb) => {
                let first_line = nhb.literal.lines().next().unwrap_or("");
                let Some(kind) = suppress_comment::classify_comment_line(first_line) else {
                    continue;
                };
                let mut span = span_of(&data.sourcepos);
                // 閉じ忘れは HtmlBlock が文書末尾まで届くので、報告位置を開始行に絞る
                if kind == SuppressCommentKind::Unclosed {
                    span.end_line = span.start_line;
                    span.end_col = (span.start_col + first_line.chars().count()).max(1);
                }
                out.push(SuppressComment {
                    kind,
                    span,
                    target_line: None,
                });
            }
            // 段落中のインラインコメント: `setoka-lint-` 接頭なら「単独行でない」誤用
            NodeValue::HtmlInline(literal)
                if suppress_comment::classify_comment_line(literal).is_some() =>
            {
                out.push(SuppressComment {
                    kind: SuppressCommentKind::NotStandalone,
                    span: span_of(&data.sourcepos),
                    target_line: None,
                });
            }
            _ => {}
        }
    }
    for c in &out {
        skipped.extend(c.span.start_line..=c.span.end_line);
    }
    let lines: Vec<&str> = source.lines().collect();
    for c in &mut out {
        c.target_line = (c.span.end_line + 1..=lines.len())
            .find(|n| !skipped.contains(n) && !suppress_comment::is_content_blank(lines[n - 1]));
    }
    out
}

/// frontmatter の生テキスト（`---` 区切り行込み）とソース上の位置を返す。
/// frontmatter がなければ None（lint の未知キー検出用）
pub(crate) fn frontmatter_raw(
    source: &str,
    opts: &MarkdownOptions,
) -> Option<(String, SourceSpan)> {
    let arena = Arena::new();
    let options = comrak_options(opts);
    let root = parse_document(&arena, source, &options);

    let first = root.first_child()?;
    let data = first.data.borrow();
    match &data.value {
        NodeValue::FrontMatter(raw) => Some((raw.clone(), span_of(&data.sourcepos))),
        _ => None,
    }
}

/// comrak の整形（`format_commonmark`）呼び出しをパニックから守る。
///
/// comrak 0.53（0.54 でも未修正）には「引用・リスト等の入れ子内の順序付き
/// リストが 9 → 10 項目で桁が増えると、項目 exit 時のマーカー幅を**次の番号**で
/// 計算して prefix を 1 バイト多く削る」バグがあり、`cm.rs::write_prefix` の
/// `prefix.len() - 2` が usize アンダーフローでパニックする。
/// 整形器のバグでビルド全体が落ちないよう捕捉して None を返す
/// （呼び出し側が原文へ縮退する）。上流修正後も防御として残す
pub(crate) fn catch_formatter_panic<T>(f: impl FnOnce() -> T) -> Option<T> {
    // 既定の panic 出力（`thread … panicked at …`）は紛らわしいので、CLI の hook が
    // 回収区間の印（recover.rs）を見て黙る。呼び出し側が警告 1 行を出す
    crate::recover::catch(f).ok()
}

/// 原文から frontmatter（区切り行込み）を取り除いた本文を返す。
/// 整形が失敗したページの縮退出力用（normalize の「frontmatter を含めない」
/// 契約だけは守る）
pub(crate) fn strip_frontmatter(source: &str, opts: &MarkdownOptions) -> String {
    match frontmatter_raw(source, opts) {
        Some((raw, _)) => source
            .strip_prefix(raw.as_str())
            .unwrap_or(source)
            .trim_start_matches('\n')
            .to_string(),
        None => source.to_string(),
    }
}

/// 全文の整形結果（[`format_document`]）。frontmatter と、その後ろに続ける整形済みの部分を
/// 分けて持つ。呼び出し側（`crate::format_document`）は LF にそろえた原稿を整形するので、
/// frontmatter だけ原稿のバイト列へ戻してから結合する（改行コードも温存する。Phase 87）
#[derive(PartialEq)]
pub(crate) struct FormattedDocument {
    /// frontmatter の生テキスト（区切り行込み・末尾の空白を除く）。渡した原稿のまま
    pub frontmatter: Option<String>,
    /// frontmatter の後ろに続ける部分（frontmatter と本文の間の空行・本文・末尾改行）
    pub rest: String,
}

/// 全文を整形する（`setoka fmt` 用）。
///
/// 本文は [`normalize_markdown`] と同じ `format_commonmark` の正規形。
/// frontmatter は YAML を再シリアライズせず**生テキストをバイト温存**して
/// 再結合する（コメント・キー順・クォートを壊さない）。
/// 末尾改行は常に 1 個、frontmatter と本文の間は空行 1 つに正規化する
///
/// comrak の整形は 1 回で正規形にならないことがある（comrak 1.2 で、空行の無い定義リストの説明に箇条書きが
/// 続く原稿・数式の直後の数字の文字参照など。PR #134 のレビュー指摘）。`setoka fmt` の直後の `fmt --check` が
/// 差分を出さないよう、出力を整形し直して変わらなくなるまで繰り返す（上限 [`FORMAT_PASSES`] 回）。上限までに
/// 変わらなくならなければ `None` を返し、呼び出し側は原稿をそのまま使う（整形のたびに変わり続ける原稿を
/// 書き戻すと、`fmt` の直後の `fmt --check` が差分を出す。PR #134 の 3 回目のレビュー指摘）。
///
/// comrak の整形は、表示を変えることもある（`*注意***重要**の` の太字が消える・URL の中の `&lt;` で
/// リンクが切れるなど）。書き方を 1 つずつ除くと漏れるので、整形した後の表示を整形の前と比べ、
/// 違えば整形しない（v0.24 Phase 120。`setoka lint --fix` の [`Outline`] と同じ考え方）。`terms` は `lint.terms` の用語辞書
/// （表記ゆれの検査の結果も比べる）
pub(crate) fn format_document(
    source: &str,
    opts: &MarkdownOptions,
    terms: &BTreeMap<String, Vec<String>>,
) -> Result<Formatted, CoreError> {
    let mut doc = format_document_once(source, opts)?;
    for _ in 1..FORMAT_PASSES {
        let again = format_document_once(&doc.joined(), opts)?;
        if again == doc {
            let formatted = doc.joined();
            // 整形済みの原稿（ふつうはこちら）は比べるまでもない
            return Ok(match formatted != source {
                true => match first_loss(source, &formatted, opts, terms)? {
                    Some(line) => Formatted::Changed { line },
                    None => Formatted::Done(doc),
                },
                false => Formatted::Done(doc),
            });
        }
        doc = again;
    }
    Ok(Formatted::Unstable)
}

/// [`format_document`] の結果
pub(crate) enum Formatted {
    Done(FormattedDocument),
    /// 整形を繰り返しても結果が変わり続ける
    Unstable,
    /// 整形すると表示が変わる・文章が消える・抑制コメントの対象が変わる。`line` は原稿での行（1 始まり）
    Changed {
        line: usize,
    },
}

/// 整形で失われるものがある最初の行。無ければ `None`
fn first_loss(
    before: &str,
    after: &str,
    opts: &MarkdownOptions,
    terms: &BTreeMap<String, Vec<String>>,
) -> Result<Option<usize>, CoreError> {
    if let Some(line) = first_changed_block(before, after, opts, terms)? {
        return Ok(Some(line));
    }
    if let Some(line) = first_extra_cell(before, opts) {
        return Ok(Some(line));
    }
    if !before.contains("setoka-lint-") {
        return Ok(None);
    }
    // 参照されていない脚注の中のコメントも見る（今は使われないが、参照を足せば使われる）
    let options = [comrak_options(opts), comrak_options_keep_footnotes(opts)];
    Ok(options.iter().find_map(|options| {
        let after = suppressed(after, options, terms);
        suppressed(before, options, terms)
            .into_iter()
            .enumerate()
            .find(|(i, (_, target))| after.get(*i).map(|(_, t)| t) != Some(target))
            .map(|(_, (line, _))| line)
    }))
}

/// ブロックの中の、表記ゆれの検査の結果。整形は文字参照を文字に戻すので、検査しなかった `&#xFF21;` が `Ａ` になり、
/// 整形した後に新しい警告が出る。対象の文字をここで定義すると lint とずれるので、hebesu の結果そのものを比べる
/// （PR #163 のレビュー指摘）。
///
/// 長音符のゆれ（`katakana-choon`）は全ページで数えないと決まらないので、カタカナを含む日本語の文字の並びで比べる
#[derive(Debug, Default, PartialEq)]
struct Wording {
    /// ルール・見つけた表記・置き換えの候補
    found: Vec<(hebesu::Rule, String, Option<String>)>,
    letters: String,
}

impl Wording {
    fn add(&mut self, text: &str, terms: &BTreeMap<String, Vec<String>>) {
        let found = hebesu::fullwidth_alphanumeric(text)
            .into_iter()
            .chain(hebesu::halfwidth_kana(text))
            .chain(hebesu::term_variants(text, terms));
        self.found
            .extend(found.map(|f| (f.rule, f.found, f.suggestion)));
        let is_japanese = |c: &char| *c > '\u{3000}' && c.is_alphabetic();
        self.letters.extend(text.chars().filter(is_japanese));
    }
}

/// 列の数を超えたセルのある、最初の表の行。表示されないので HTML では分からないが、整形すると原稿から消える
/// （`| a|b | 説明 |` のように `|` のエスケープを忘れると起きる）
fn first_extra_cell(source: &str, opts: &MarkdownOptions) -> Option<usize> {
    let arena = Arena::new();
    let root = parse_document(&arena, source, &comrak_options_keep_footnotes(opts));
    let lines = line_starts(source);
    root.descendants()
        .filter(|n| matches!(n.data.borrow().value, NodeValue::TableRow(_)))
        .find_map(|row| {
            let end = row.last_child()?.data.borrow().sourcepos.end;
            let start = lines.get(end.line.checked_sub(1)?)? + end.column;
            let rest = source.get(start..)?.lines().next()?;
            (!rest.trim_matches(['|', ' ', '\t']).is_empty()).then_some(end.line)
        })
}

/// 抑制コメントの対象の行。整形の前後で同じなら、同じ所の同じ警告を抑制している
#[derive(Debug, Default, Clone, PartialEq)]
struct Target {
    /// 行の先頭までの文章の長さ（同じ文の別の行と区別する。行番号は整形で動く）
    offset: usize,
    text: String,
}

/// 抑制コメントごとの、コメントの行と、対象の行・その行の表記ゆれの検査の結果。
///
/// 検査の結果をブロックで比べるだけでは、同じ警告が抑制した行から別の行へ移るのを見逃す
/// （`Node&#46;js` の次の行に `&#78;ode`。PR #163 のレビュー指摘）
fn suppressed(
    source: &str,
    options: &Options,
    terms: &BTreeMap<String, Vec<String>>,
) -> Vec<(usize, (Option<Target>, Wording))> {
    let arena = Arena::new();
    let root = parse_document(&arena, source, options);
    let mut targets: BTreeMap<usize, Target> = BTreeMap::new();
    let mut offset = 0;
    for node in root.descendants() {
        let data = node.data.borrow();
        let text = match &data.value {
            NodeValue::Text(text) => text.as_ref(),
            NodeValue::Code(code) => &code.literal,
            NodeValue::Math(math) => &math.literal,
            NodeValue::CodeBlock(code) => &code.info,
            _ => continue,
        };
        let target = targets
            .entry(data.sourcepos.start.line)
            .or_insert_with(|| Target {
                offset,
                text: String::new(),
            });
        target.text.push_str(text);
        offset += text.len();
    }
    let lines = line_starts(source);
    let urls = url_ranges(source, &decorated(root, source, &lines));
    let segments = text_spans(root, source, &lines, &urls);
    suppress_comments(root, source)
        .iter()
        .map(|c| {
            let mut wording = Wording::default();
            for s in &segments {
                if Some(s.span.start_line) == c.target_line {
                    wording.add(&s.text, terms);
                }
            }
            let target = c.target_line.and_then(|n| targets.get(&n).cloned());
            (c.span.start_line, (target, wording))
        })
        .collect()
}

/// 整形の前後で、表示（HTML）か表記ゆれの検査の結果が変わる最初のブロックの、整形前の行。変わらなければ `None`
fn first_changed_block(
    before: &str,
    after: &str,
    opts: &MarkdownOptions,
    terms: &BTreeMap<String, Vec<String>>,
) -> Result<Option<usize>, CoreError> {
    if let Some(line) = first_difference(before, after, &comrak_options(opts), terms)? {
        return Ok(Some(line));
    }
    // 参照されていない脚注の定義は表示されないが、整形は書き直す（PR #163 のレビュー指摘）
    match before.contains("[^") {
        true => first_difference(before, after, &comrak_options_keep_footnotes(opts), terms),
        false => Ok(None),
    }
}

fn first_difference(
    before: &str,
    after: &str,
    options: &Options,
    terms: &BTreeMap<String, Vec<String>>,
) -> Result<Option<usize>, CoreError> {
    let mut before = blocks(before, options, terms)?.into_iter();
    let mut after = blocks(after, options, terms)?.into_iter();
    let mut last = 1;
    loop {
        match (before.next(), after.next()) {
            (None, None) => return Ok(None),
            (Some((line, a)), Some((_, b))) if a == b => last = line,
            (Some((line, _)), _) => return Ok(Some(line)),
            (None, Some(_)) => return Ok(Some(last)),
        }
    }
}

/// ブロックの HTML と、表記ゆれの検査の結果
type Shown = (String, Wording);

/// いちばん外側のブロックごとの、原稿での行と、HTML と表記ゆれの検査の結果。情報文字列（`title=` など）も
/// HTML に含める
fn blocks(
    source: &str,
    options: &Options,
    terms: &BTreeMap<String, Vec<String>>,
) -> Result<Vec<(usize, Shown)>, CoreError> {
    // 記号の違う箇条書きが続くとき、整形が間に入れて分けるコメント。表示されない
    const END_LIST: &str = "<!-- end list -->\n";
    let arena = Arena::new();
    let mut options = options.clone();
    options.render.full_info_string = true;
    let mut out = Vec::new();
    let root = parse_document(&arena, source, &options);
    // 整形は、定義リストの説明の前に空行を足すことがある。説明が段落（`<p>`）になるだけなので、前後とも段落として比べる
    for node in root.descendants() {
        if let NodeValue::DescriptionItem(item) = &mut node.data.borrow_mut().value {
            item.tight = false;
        }
    }
    let lines = line_starts(source);
    let urls = url_ranges(source, &decorated(root, source, &lines));
    for node in root.children() {
        let mut html = String::new();
        format_html(node, &options, &mut html)?;
        let mut html = html.replace(END_LIST, "");
        // リストの詰め方（tight）は、項目の段落の `<p>` で HTML に出る。注記の中の段落には comrak が必ず `<p>` を
        // 付けるが、折りたたみ（`[!NOTE]-`）は外側のリストの詰め方に従うので、ここで足して比べる
        for alert in node.descendants() {
            if matches!(alert.data.borrow().value, NodeValue::Alert(_)) {
                for list in alert.ancestors() {
                    if let NodeValue::List(list) = &list.data.borrow().value {
                        html.push_str(if list.tight { "tight" } else { "loose" });
                    }
                }
            }
        }
        let mut wording = Wording::default();
        for s in text_spans(node, source, &lines, &urls) {
            wording.add(&s.text, terms);
        }
        if !html.is_empty() {
            out.push((node.data.borrow().sourcepos.start.line, (html, wording)));
        }
    }
    Ok(out)
}

/// 整形を繰り返す上限の回数（[`format_document`]）。今わかっている原稿（定義リスト・数式の直後の文字参照）は
/// 2 回で変わらなくなる。情報文字列の `&amp;amp;…` は 1 回ごとに文字参照を 1 段ずつ外すので、段の数だけ変わり続ける
/// （0.59 から。上限を超えたら整形しない）
const FORMAT_PASSES: usize = 4;

impl FormattedDocument {
    /// frontmatter と後ろの部分をつないだ全文（LF。整形し直すときの入力）
    fn joined(&self) -> String {
        match &self.frontmatter {
            Some(raw) => format!("{raw}{}", self.rest),
            None => self.rest.clone(),
        }
    }
}

fn format_document_once(
    source: &str,
    opts: &MarkdownOptions,
) -> Result<FormattedDocument, CoreError> {
    let arena = Arena::new();
    // 脚注定義の位置・未参照定義を温存する（fmt は書き手の構成を動かさない）
    let options = comrak_options_keep_footnotes(opts);
    let root = parse_document(&arena, source, &options);

    // frontmatter の生テキスト（区切り行込み）を退避して detach
    // （format_commonmark が生テキストごと再出力してしまうため。normalize と同じ）
    let mut fm_raw: Option<String> = None;
    if let Some(first) = root.first_child() {
        if let NodeValue::FrontMatter(raw) = &first.data.borrow().value {
            fm_raw = Some(raw.clone());
        }
        if fm_raw.is_some() {
            first.detach();
        }
    }

    let mut body = String::new();
    format_commonmark(root, &options, &mut body)?;
    let body = restore_setoka_syntax(body, opts);
    // 全角空白だけの段落は表示される行なので、末尾にあっても落とさない
    let body = body.trim_ascii_end();

    let rest = match (&fm_raw, body.is_empty()) {
        (Some(_), true) => "\n".to_string(),
        (Some(_), false) => format!("\n\n{body}\n"),
        (None, true) => String::new(),
        (None, false) => format!("{body}\n"),
    };
    Ok(FormattedDocument {
        frontmatter: fm_raw.map(|raw| raw.trim_end().to_string()),
        rest,
    })
}

/// 本文を h2/h3 見出し境界で分割したプレーンテキストセクションを返す（検索インデックス用）。
///
/// - 先頭は常にリード文セクション（anchor/heading = None。本文が無くても返す）
/// - h4〜h6 と h1 は境界にせず、見出しテキストを現セクションの本文に含める
/// - 収集: `Text` / インライン `Code`（API 名検索のため含める）。
///   `SoftBreak` / `LineBreak` は空白、ブロック要素の末尾で改行 1 つ
/// - 除外: frontmatter・生 HTML。**フェンスコードブロック**は既定で除外だが
///   `index_code = true`（`search.index_code`）のとき本文を含める。ただし
///   インデントコードブロック（非フェンス）と、特別レンダリングされる言語
///   （[`crate::is_special_render_lang`]。無効化されてプレーン表示なら索引対象）は除外
///
/// ⚠️ アンカー同期: [`extract_meta`]・HTML 化と同じく Anchorizer を
/// **全見出し（h1〜h6）文書順**で回す。境界にしない見出しも必ず anchorize する。
/// keep_footnotes 版オプションは使わない（採番が render とずれるため）
pub(crate) fn extract_plain_sections(
    source: &str,
    opts: &MarkdownOptions,
    index_code: bool,
    project_root: Option<&Path>,
) -> Result<Vec<PlainSection>, CoreError> {
    let arena = Arena::new();
    let options = comrak_options(opts);
    let root = parse_document(&arena, source, &options);

    let mut collector = SectionCollector {
        anchorizer: Anchorizer::new(),
        done: Vec::new(),
        current: PlainSection {
            anchor: None,
            heading: None,
            body: String::new(),
        },
        opts,
        index_code,
        project_root,
    };
    collector.visit(root);
    let mut sections = collector.finish();
    for section in &mut sections {
        section.body = section.body.trim().to_string();
    }
    Ok(sections)
}

/// [`extract_plain_sections`] の走査の状態。今のセクション（`current`）は常にあるので、
/// 本文は `current.body` へ足す（10-12 レビューの R10。v0.23 Phase 110 までは
/// `Vec<PlainSection>` の `last_mut().unwrap()` で今のセクションを取っていた）
struct SectionCollector<'o> {
    anchorizer: Anchorizer,
    /// 閉じたセクション（文書順）
    done: Vec<PlainSection>,
    /// 今のセクション（先頭はリード文）
    current: PlainSection,
    opts: &'o MarkdownOptions,
    index_code: bool,
    project_root: Option<&'o Path>,
}

impl SectionCollector<'_> {
    /// 今のセクションを閉じて、見出しから新しいセクションを始める
    fn start_section(&mut self, anchor: String, heading: String) {
        let next = PlainSection {
            anchor: Some(anchor),
            heading: Some(heading),
            body: String::new(),
        };
        self.done.push(std::mem::replace(&mut self.current, next));
    }

    /// 閉じたセクションと今のセクションを文書順に返す
    fn finish(mut self) -> Vec<PlainSection> {
        self.done.push(self.current);
        self.done
    }

    fn visit<'a>(&mut self, node: &'a AstNode<'a>) {
        {
            let data = node.data.borrow();
            match &data.value {
                NodeValue::FrontMatter(_) | NodeValue::HtmlBlock(_) | NodeValue::HtmlInline(_) => {
                    return;
                }
                NodeValue::CodeBlock(cb) => {
                    let (lang, meta) = parse_fence_info(&cb.info);
                    // Markdown 断片（```include）は散文なので indexCode と無関係に
                    // 常に索引する。記法を落としたプレーンテキストを現セクションへ
                    // 足す（見出し境界は作らない = 断片に見出しは来ない契約）。
                    // 読めない場合は黙って諦める（既存の include と同じ方針）
                    if lang == Some(fragment::FRAGMENT_LANG) {
                        if let (Some(spec), Some(root)) = (&meta.include, self.project_root)
                            && let Ok(text) = crate::include::resolve_include(root, spec)
                        {
                            self.current
                                .body
                                .push_str(&fragment::collect_plain_text(&text, self.opts));
                        }
                        return;
                    }
                    // 既定は除外。`index_code` の opt-in 時のみ、フェンスコードブロックに限り
                    // 本文を含める（インデントコードは公開ドキュメントの「フェンス」に合わせ除外）。
                    // 特別レンダリングされる言語（図・仕様・数式ソース）は検索ノイズなので除外
                    // — ただし機能が無効でプレーンコード表示になる場合は見えるまま索引する
                    let lang = lang.unwrap_or("");
                    if !self.index_code
                        || !cb.fenced
                        || crate::is_special_render_lang(lang, self.opts)
                    {
                        return;
                    }
                    // コンテンツインクルードは literal が空なので、参照先を読んで索引する
                    // （表示されている内容を検索できる、を保つ。読めない場合は黙って諦め、
                    // エラーの可視化は描画のエラーボックスと `setoka check` の責務）
                    match (&meta.include, self.project_root) {
                        (Some(spec), Some(root)) => {
                            if let Ok(text) = crate::include::resolve_include(root, spec) {
                                self.current.body.push_str(&text);
                            }
                        }
                        _ => self.current.body.push_str(&cb.literal),
                    }
                    // return せず末尾のブロック改行へ流し、トークンの文脈を切る
                }
                NodeValue::Heading(heading) => {
                    let text = collect_text(node);
                    let id = self.anchorizer.anchorize(&text);
                    if heading.level == 2 || heading.level == 3 {
                        // 境界: 新しいセクションを開始（自見出しは body に含めず、
                        // builder が heading フィールドへ重み付きで別計上する）
                        self.start_section(id, text);
                    } else {
                        // h1・h4〜h6 は境界にしない（テキストは検索対象として本文に残す）
                        self.current.body.push_str(&text);
                        self.current.body.push('\n');
                    }
                    return; // 見出し配下は collect_text で回収済み
                }
                NodeValue::Text(literal) => self.current.body.push_str(literal),
                NodeValue::Code(code) => self.current.body.push_str(&code.literal),
                NodeValue::LineBreak | NodeValue::SoftBreak => self.current.body.push(' '),
                _ => {}
            }
        }

        for child in node.children() {
            self.visit(child);
        }

        // 段落・リスト項目等の区切りで改行を入れる（トークナイズの文脈を切る）
        if node.data.borrow().value.block() {
            let body = &mut self.current.body;
            if !body.is_empty() && !body.ends_with('\n') {
                body.push('\n');
            }
        }
    }
}

/// 見出しノード配下のプレーンテキストを収集する。
/// comrak の header_ids 拡張と同じ規則（Text/Code はリテラル、改行は空白）に合わせる
fn collect_text<'a>(node: &'a AstNode<'a>) -> String {
    let mut out = String::new();
    collect_text_into(node, &mut out);
    out
}

fn collect_text_into<'a>(node: &'a AstNode<'a>, out: &mut String) {
    match &node.data.borrow().value {
        NodeValue::Text(literal) => out.push_str(literal),
        NodeValue::Code(code) => out.push_str(&code.literal),
        // comrak の header_ids（Anchorizer）は見出し内数式の literal を採番に含める。
        // ここで落とすと TOC・リンク検査のアンカーが本文とずれる
        NodeValue::Math(math) => out.push_str(&math.literal),
        NodeValue::LineBreak | NodeValue::SoftBreak => out.push(' '),
        _ => {
            for child in node.children() {
                collect_text_into(child, out);
            }
        }
    }
}

/// lint（`code-block-meta`）用: fenced コードブロックの情報文字列と位置・コード行数
pub(crate) struct FenceMeta {
    pub info: String,
    /// ブロック全体の位置（診断表示には開始行を使う）
    pub span: SourceSpan,
    /// コード本文の行数（行ハイライトの範囲外検査用）
    pub code_lines: usize,
    /// `tab=` が実際にグループを作れるか（隣接する兄弟にも `tab=` がある）。
    /// false のまま `tab=` が書かれていると「指定したのに効かない」ので lint が警告する
    pub tab_grouped: bool,
}

/// フェンスコードブロック 1 つを本文つきで返す（core の外で本文を解釈する検査用）
pub struct FenceBlock {
    /// 情報文字列の先頭トークン（` ```openapi ` なら `Some("openapi")`）
    pub lang: Option<String>,
    /// フェンス本文（改行込み）
    pub body: String,
    /// ブロック全体の位置（診断表示には開始行を使う）
    pub span: SourceSpan,
}

/// 1 段落ぶんのインラインの Markdown を HTML にする（`site.footer` 等。外側の `<p>` は外す）。
/// リンク・画像の URL は `rewrite` で書き換える（サイト内のパスに base を前置する等。
/// `None` なら書いたまま）。本文と同じ comrak の設定で描画する（生 HTML も通る = 本文と同じく
/// 書き手が書いたもの）。frontmatter の区切りは見ない
pub fn render_inline_markdown(
    text: &str,
    opts: &MarkdownOptions,
    rewrite: &dyn Fn(&str) -> Option<String>,
) -> Result<String, CoreError> {
    let arena = Arena::new();
    let mut options = comrak_options(opts);
    options.extension.front_matter_delimiter = None;
    let root = parse_document(&arena, text, &options);
    for node in root.descendants() {
        let mut data = node.data.borrow_mut();
        if let NodeValue::Link(link) | NodeValue::Image(link) = &mut data.value
            && let Some(rewritten) = rewrite(&link.url)
        {
            link.url = rewritten;
        }
    }
    let mut out = String::new();
    comrak::format_html(root, &options, &mut out)?;
    let html = out.trim();
    Ok(html
        .strip_prefix("<p>")
        .and_then(|s| s.strip_suffix("</p>"))
        .unwrap_or(html)
        .to_string())
}

/// fenced コードブロックを本文つきで列挙する。comrak を触るのはこのモジュールだけ
/// なので、`setoka check` の apispec 検証のように本文を crate 外で解釈する経路は
/// これを使う（[`extract_fence_meta`] は情報文字列と行数しか持たない）
pub fn extract_fence_blocks(source: &str, opts: &MarkdownOptions) -> Vec<FenceBlock> {
    let arena = Arena::new();
    let options = comrak_options(opts);
    let root = parse_document(&arena, source, &options);
    let mut out = Vec::new();
    for node in root.descendants() {
        let data = node.data.borrow();
        if let NodeValue::CodeBlock(cb) = &data.value {
            if !cb.fenced {
                continue;
            }
            out.push(FenceBlock {
                lang: cb
                    .info
                    .split_whitespace()
                    .next()
                    .filter(|s| !s.is_empty())
                    .map(str::to_string),
                body: cb.literal.clone(),
                span: span_of(&data.sourcepos),
            });
        }
    }
    out
}

/// fenced コードブロックだけを列挙する（インデントコードは対象外）
pub(crate) fn extract_fence_meta(source: &str, opts: &MarkdownOptions) -> Vec<FenceMeta> {
    let arena = Arena::new();
    let options = comrak_options(opts);
    let root = parse_document(&arena, source, &options);
    let mut out = Vec::new();
    for node in root.descendants() {
        let data = node.data.borrow();
        if let NodeValue::CodeBlock(cb) = &data.value {
            if !cb.fenced {
                continue;
            }
            let code_lines = cb.literal.lines().count();
            let span = span_of(&data.sourcepos);
            let info = cb.info.clone();
            drop(data);
            out.push(FenceMeta {
                info,
                span,
                code_lines,
                tab_grouped: tabs::has_tab_neighbor(node, opts),
            });
        }
    }
    out
}

fn span_of(sourcepos: &comrak::nodes::Sourcepos) -> SourceSpan {
    SourceSpan {
        start_line: sourcepos.start.line,
        start_col: sourcepos.start.column,
        end_line: sourcepos.end.line,
        end_col: sourcepos.end.column,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// インラインノード（リンク）の sourcepos が行・列とも正確なことの実測
    /// （linkcheck の診断位置の前提。ずれるようなら表示を行番号のみに落とす）
    #[test]
    fn リンクの_sourcepos_は行と列を正しく指す() {
        let source = "# 見出し\n\n本文 [リンク](target.md) と ![画像](img.png)。\n\n- 項目の [中のリンク](other.md#frag)\n";
        let refs = extract_link_refs(source, &MarkdownOptions::default());
        assert_eq!(refs.len(), 3);

        assert_eq!(refs[0].url, "target.md");
        assert!(!refs[0].is_image);
        assert_eq!(refs[0].span.start_line, 3);
        // 「本文 」= 本文(6 バイト) + 空白(1) の次 = 8 バイト目（col は 1 始まりバイト位置）
        assert_eq!(refs[0].span.start_col, 8);

        assert_eq!(refs[1].url, "img.png");
        assert!(refs[1].is_image);
        assert_eq!(refs[1].span.start_line, 3);

        assert_eq!(refs[2].url, "other.md#frag");
        assert_eq!(refs[2].span.start_line, 5);
    }

    fn formatted(source: &str, opts: &MarkdownOptions) -> String {
        match format_document(source, opts, &BTreeMap::new()).unwrap() {
            Formatted::Done(doc) => doc.rest,
            _ => panic!("整形できない:\n{source}"),
        }
    }

    /// 警告の行は、原因のあるブロック（PR #163 のレビュー指摘）
    #[test]
    fn 整形を見送る行は原因のブロックを指す() {
        let line = |source: &str| match format_document(
            source,
            &MarkdownOptions::default(),
            &BTreeMap::new(),
        ) {
            Ok(Formatted::Changed { line }) => line,
            _ => panic!("見送らない:\n{source}"),
        };
        for cause in [
            "&#xFF21;",
            "A&#xFF65;B",
            "*注意***重要**の",
            "- a\n- &#xFF21;",
            "[^1]: &#xFF21;",
            "[^1]: *注意***重要**の",
        ] {
            assert_eq!(line(&format!("# 題\n\n{cause}\n")), 3, "{cause}");
            for before in ["Ａ\n", "* a\n+ b\n"] {
                let source = format!("---\ntitle: t\n---\n\n{before}\n{cause}\n\n最終段落。\n");
                assert_eq!(line(&source), 6 + before.lines().count(), "{source}");
            }
        }
        // 表は、列の数を超えた行
        assert_eq!(line("| a | b |\n|---|---|\n| 1 | 2 |\n| 1 | 2 | 3 |\n"), 4);
    }

    /// フェンス情報文字列の表示メタ（title / 行ハイライト / 行番号）は
    /// fmt の正規化で逐語温存され、冪等であること（Phase 39 の不変条件）
    #[test]
    fn fmt_はフェンスの表示メタを温存し冪等() {
        let source = "# 見出し\n\n```rust title=\"src/main.rs\" {2,4-6} showLineNumbers\nfn main() {}\n```\n";
        let opts = MarkdownOptions::default();
        // frontmatter の無い原稿なので、整形結果は `rest` だけ
        let once = formatted(source, &opts);
        assert!(
            once.contains("```rust title=\"src/main.rs\" {2,4-6} showLineNumbers\n"),
            "情報文字列が逐語温存される:\n{once}"
        );
        let twice = formatted(&once, &opts);
        assert_eq!(once, twice, "冪等");
    }
}
