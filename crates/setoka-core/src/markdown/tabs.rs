//! タブ / コードグループ（` ```rust tab="Rust" `）。
//!
//! **隣接する** `tab=` 付きフェンスを 1 つのタブグループへ束ねる。素の Markdown
//! ビューアではコードが縦に並ぶだけなので壊れない（判断軸「素のビューアで壊れない」）。
//!
//! 切り替えは radio + CSS の `order` だけで、クライアント JS はゼロ。
//! ラジオの `name` はページ内で一意な連番にする（同じページに複数グループが
//! 置かれたとき、名前が衝突すると別グループのタブが巻き添えで切り替わる）。
//!
//! 記法として `:::tabs`（comrak の `block_directive`）を採らなかった理由は
//! ROADMAP-history.md の Phase 50 を参照（同じ長さのフェンスがネストできない・info が
//! 丸ごと class に入る・素のビューアで `:::` が見える）。

use comrak::Arena;
use comrak::nodes::{AstNode, NodeValue};

use crate::MarkdownOptions;
use crate::markdown::fence::parse_fence_info;
use crate::markdown::{escape_html, new_html_block};

/// タブの成員（[`member_label`] が見出しを返すコードブロック）と見出しを文書順に集める。
///
/// ⚠️ 断片を展開する**前**の木で呼ぶ（`render_body_html` の順序。lint の
/// `extract_fence_meta` も原文の木で同じ判定をするので、空の断片を展開しても
/// グループの判定が lint とずれない）
pub(crate) fn collect_members<'a>(
    root: &'a AstNode<'a>,
    opts: &MarkdownOptions,
) -> Vec<(&'a AstNode<'a>, String)> {
    root.descendants()
        .filter_map(|node| member_label(node, opts).map(|label| (node, label)))
        .collect()
}

/// 隣り合う成員を 1 つのタブグループにまとめる（開始・各タブ・終了の HtmlBlock を差し込む）。
///
/// 「隣り合う」は**兄弟として直接つながっていること**で判定するので、間に段落が
/// 挟まればそこでグループが切れる（著者が意図せず巻き込まれない）。1 枚だけのタブは
/// グループにしない（切り替え先が無く、ラベルだけが浮く）
pub(crate) fn group<'a>(arena: &'a Arena<'a>, members: &[(&'a AstNode<'a>, String)]) {
    let mut member_idx = 0;
    let mut group_seq = 0;
    while member_idx < members.len() {
        let mut end = member_idx + 1;
        while end < members.len()
            && members[end - 1]
                .0
                .next_sibling()
                .is_some_and(|next| std::ptr::eq(next, members[end].0))
        {
            end += 1;
        }
        if end - member_idx >= 2 {
            let start = members[member_idx].0.data.borrow().sourcepos.start;
            for (i, (node, label)) in members[member_idx..end].iter().enumerate() {
                if i == 0 {
                    node.insert_before(new_html_block(arena, open_group(group_seq), start));
                }
                node.insert_before(new_html_block(arena, open_tab(group_seq, i, label), start));
            }
            members[end - 1]
                .0
                .insert_after(new_html_block(arena, CLOSE_GROUP.to_string(), start));
            group_seq += 1;
        }
        member_idx = end;
    }
}

/// このノードが `tab=` 付きのコードブロックなら見出しを返す。
/// 特別レンダリング言語（mermaid / 仕様 / math）は表示メタを無視する契約なので除く
fn tab_label(node: &AstNode, opts: &MarkdownOptions) -> Option<String> {
    let data = node.data.borrow();
    let NodeValue::CodeBlock(cb) = &data.value else {
        return None;
    };
    let (lang, meta) = parse_fence_info(&cb.info);
    if lang.is_some_and(|l| crate::is_special_render_lang(l, opts)) {
        return None;
    }
    // Markdown 断片（```include）は展開で消えるノードなのでタブ成員にしない
    // （lint も同じ判定を共有するため、tab= を書いても両側一貫して無視される）
    if lang == Some(crate::markdown::fragment::FRAGMENT_LANG) {
        return None;
    }
    meta.tab
}

/// タブの成員なら見出しを返す（`tab=` があり、**隣接する兄弟にも `tab=` がある**）。
///
/// 描画（`render_body_html` の [`collect_members`]）と lint（`code-block-meta` の
/// [`has_tab_neighbor`]）が**この判定を共有する**。片方だけ変えると「lint は黙るのに
/// `tab=` が無視される」という、いちばん気づけない壊れ方になる。
///
/// 1 枚だけのタブをグループにしないのは、切り替え先が無くラベルだけが浮くため。
fn member_label(node: &AstNode, opts: &MarkdownOptions) -> Option<String> {
    let label = tab_label(node, opts)?;
    let neighbor_is_tab = |n: Option<&AstNode>| n.is_some_and(|n| tab_label(n, opts).is_some());
    (neighbor_is_tab(node.previous_sibling()) || neighbor_is_tab(node.next_sibling()))
        .then_some(label)
}

/// タブグループを作れるか（[`member_label`] の判定。lint が使う）
pub(crate) fn has_tab_neighbor(node: &AstNode, opts: &MarkdownOptions) -> bool {
    member_label(node, opts).is_some()
}

/// グループ全体の開始タグ。`seq` はページ内で一意な連番
pub(crate) fn open_group(seq: usize) -> String {
    format!("<div class=\"tabs\" data-tabs=\"{seq}\">")
}

/// グループ全体の終了タグ（最後のパネルも閉じる）
pub(crate) const CLOSE_GROUP: &str = "</div></div>";

/// 1 タブぶんの開始マークアップ（ラジオ・ラベル・パネル開始）。
///
/// `index == 0` を `checked` にする。2 つ目以降は直前のパネルを閉じてから開く
/// （パネルは `<div class="tab-panel">` で、閉じは次のタブの開始か
/// [`CLOSE_GROUP`] が受け持つ）。
pub(crate) fn open_tab(seq: usize, index: usize, label: &str) -> String {
    let id = format!("yz-tab-{seq}-{index}");
    let name = format!("yz-tabs-{seq}");
    let checked = if index == 0 { " checked" } else { "" };
    // 2 つ目以降は直前のパネルを閉じる
    let close_prev = if index == 0 { "" } else { "</div>" };
    format!(
        "{close_prev}<input class=\"tab-radio\" type=\"radio\" name=\"{name}\" id=\"{id}\"{checked}>\
         <label class=\"tab-label\" for=\"{id}\">{}</label>\
         <div class=\"tab-panel\">",
        escape_html(label)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 先頭のタブだけが_checked_になる() {
        assert!(open_tab(0, 0, "Rust").contains(" checked>"));
        assert!(!open_tab(0, 1, "TypeScript").contains(" checked>"));
    }

    #[test]
    fn 二つ目以降は直前のパネルを閉じる() {
        assert!(!open_tab(0, 0, "a").starts_with("</div>"));
        assert!(open_tab(0, 1, "b").starts_with("</div>"));
    }

    #[test]
    fn ラジオ名はグループごとに変わる() {
        // 同じページに 2 グループ置いても切り替えが巻き添えにならない
        assert!(open_tab(0, 0, "a").contains("name=\"yz-tabs-0\""));
        assert!(open_tab(1, 0, "a").contains("name=\"yz-tabs-1\""));
    }

    #[test]
    fn 見出しはエスケープされる() {
        let html = open_tab(0, 0, "<script>&\"");
        assert!(html.contains("&lt;script&gt;&amp;&quot;"), "{html}");
        assert!(!html.contains("<script>"));
    }
}
