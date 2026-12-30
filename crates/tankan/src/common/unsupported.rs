//! 構文エラーのうち、mermaid では正しい書き方を「未対応の構文」に分け直す（v0.24 Phase 117）。
//!
//! パーサは読めない行をすべて [`Error::Parse`]（書き間違いの可能性）で返す。その中には、mermaid が
//! 受け付けるが tankan が対応していない書き方（`accTitle:`・flowchart のエッジの id など）が混ざる。
//! 呼び出し側は `Parse` を利用者に警告するので、そのままだと正しい図を書き間違いと報告する
//! （mermaid 12.4.1 の docs・例・テストの図 3,295 件で 9.6%）。
//!
//! 図種ごとのパーサに分岐を散らさず、パースに失敗した後でここだけを通す。成功した図には影響しない。
//! パーサがその書き方に対応したら、エラーにならないのでここの行は使われなくなる（消してよい）

use crate::common::lines::{Line, lines};
use crate::error::Error;
use crate::kind::{DiagramKind, keyword_of, trim_line};

/// [`Error::Parse`] の行が、mermaid では正しい書き方なら [`Error::UnsupportedSyntax`] に変える
pub(crate) fn reclassify(kind: DiagramKind, source: &str, error: Error) -> Error {
    let Error::Parse { line, message } = error else {
        return error;
    };
    match construct(kind, source, line, &message) {
        Some(construct) => Error::UnsupportedSyntax {
            line,
            construct: construct.to_string(),
        },
        None => Error::Parse { line, message },
    }
}

/// `line` 行目（1 始まり）が使っている未対応の書き方の名前
fn construct(kind: DiagramKind, source: &str, line: usize, message: &str) -> Option<&'static str> {
    // コメント・ディレクティブ・frontmatter は図の中身ではないので、引用符や括弧を数えない
    // （PR #156 のレビュー指摘。コメントの引用符で判定が変わっていた）
    let body: Vec<(usize, &str)> = lines(source)
        .filter_map(|l| match l {
            Line::Body { no, text, .. } => Some((no, text)),
            Line::Frontmatter { .. } => None,
        })
        .collect();
    // ヘッダだけの図（mermaid は空の図として描く）。このエラーの行番号は原文の最後の行や 1 行目で、コメントや
    // 空行を指すことがあるので、行を探す前に決める（PR #156 のレビュー指摘）
    if let [(_, "gantt" | "pie" | "timeline" | "packet" | "packet-beta")] = body[..] {
        return Some("中身の無い図");
    }
    let at = body.iter().position(|&(no, _)| no == line)?;
    let body: Vec<&str> = body.into_iter().map(|(_, text)| text).collect();
    let text = body[at];
    // どの図種でも書けるもの
    if in_accessibility(&body, at) {
        return Some("accTitle / accDescr");
    }
    if in_multiline_text(&body, at, '"') || in_multiline_text(&body, at, '`') {
        return Some("複数行の文字列");
    }
    match kind {
        DiagramKind::Flowchart => flowchart(text),
        DiagramKind::Sequence => sequence(text),
        DiagramKind::Class => class(text),
        DiagramKind::State => state(text),
        DiagramKind::Er => er(text),
        DiagramKind::Gantt => gantt(text, message),
        // `timeline TD`（向きの指定など。mermaid はヘッダの行の続きを読む）
        DiagramKind::Timeline if text.starts_with("timeline ") => Some("timeline の行の続き"),
        DiagramKind::Mindmap if text.starts_with("mindmap ") => Some("mindmap の行の続き"),
        // `root((` のように、括弧を次の行で閉じるノード
        DiagramKind::Mindmap => in_multiline_brackets(&body, at).then_some("複数行のノード"),
        _ => None,
    }
}

/// `accTitle: …`・`accDescr: …`・`accDescr { … }`（複数行）
fn in_accessibility(body: &[&str], at: usize) -> bool {
    let is_acc = |t: &str| {
        ["accTitle", "accDescr"].iter().any(|k| {
            t.strip_prefix(k)
                .is_some_and(|rest| rest.trim_start().starts_with([':', '{']))
        })
    };
    if is_acc(body[at]) {
        return true;
    }
    let mut open = false;
    for t in &body[..at] {
        if open {
            open = !t.contains('}');
        } else {
            open = is_acc(t) && t.contains('{') && !t.contains('}');
        }
    }
    open
}

/// `at` 番目の行が、`quote` で囲んだ複数行にまたがる文字列の中（開く行・閉じる行を含む）にあるか。
/// 引用符が全体で奇数個なら閉じ忘れなので、書き間違いのまま残す
fn in_multiline_text(body: &[&str], at: usize, quote: char) -> bool {
    let count = |lines: &[&str]| -> usize { lines.iter().map(|t| t.matches(quote).count()).sum() };
    let odd = |n: usize| n % 2 == 1;
    !odd(count(body)) && (odd(count(&body[..at])) || odd(count(&body[at..=at])))
}

fn flowchart(text: &str) -> Option<&'static str> {
    // `A e1@--> B`（エッジの id）
    let edge_id = text.match_indices('@').any(|(i, _)| {
        let rest = text[i + 1..].trim_start_matches(['<', 'o', 'x']);
        ["--", "==", "-.", "~~"].iter().any(|e| rest.starts_with(e))
            && text[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_')
    });
    if edge_id {
        return Some("エッジの id（@）");
    }
    // `A .-> B`（点が 1 つの点線）
    if text.contains(" .->") {
        return Some(".->");
    }
    // `graph >`（記号の向き）
    let mut words = text.split_whitespace();
    let header = matches!(words.next(), Some("graph" | "flowchart"));
    (header && matches!(words.next(), Some(">" | "<" | "^" | "v"))).then_some("記号で書いた向き")
}

fn sequence(text: &str) -> Option<&'static str> {
    match keyword_of(text) {
        "par_over" => return Some("par_over"),
        "autonumber" if text.contains('.') => return Some("小数の autonumber"),
        "details" => return Some("details"),
        _ => {}
    }
    // `title: 題`（`title 題` は読める）
    if text.starts_with("title:") {
        return Some("title:");
    }
    // 矢印は最初の `:` より前にある（メッセージの文章は見ない）
    let arrow = text.split(':').next().unwrap_or(text);
    if ["|\\", "\\|", "|/", "/|", "-\\\\", "\\\\-", "-//", "//-"]
        .iter()
        .any(|a| arrow.contains(a))
    {
        return Some("片側だけの矢印");
    }
    arrow.contains("()").then_some("中央につなぐ矢印（()）")
}

fn class(text: &str) -> Option<&'static str> {
    if [
        "()--", "()..", "--()", "..()", "-- ()", ".. ()", "() --", "() ..",
    ]
    .iter()
    .any(|l| text.contains(l))
    {
        return Some("lollipop（()--）");
    }
    if text.matches('`').count() >= 2 {
        return Some("バッククォートで囲んだ名前");
    }
    let rest = text.strip_prefix("class ")?;
    if rest.contains("[\"") && rest.contains("\"]") {
        return Some("クラスのラベル（[\"…\"]）");
    }
    if rest.contains("<<") && rest.contains(">>") {
        return Some("class の行の <<…>>");
    }
    (rest.contains('{') && rest.ends_with('}')).then_some("1 行のクラス本体")
}

fn state(text: &str) -> Option<&'static str> {
    match keyword_of(text) {
        "click" => return Some("click"),
        "scale" => return Some("scale"),
        "hide" => return Some("hide"),
        // `note "…" as N1`（位置の無い note）
        "note" if text.contains('"') && text.contains(" as ") => return Some("位置の無い note"),
        "state" if text.contains("[[") && text.contains("]]") => return Some("[[…]]"),
        "state" if text.contains('{') && text.ends_with('}') => return Some("1 行の複合状態"),
        // `state S1: 説明`・`state "名前" as S1: 説明`
        "state" if text.contains(':') && !text.contains('{') => return Some("state の行の説明"),
        _ => {}
    }
    if text.contains(" %%") {
        return Some("行末のコメント");
    }
    // 複合状態の `{` だけの行
    (text == "{").then_some("次の行で開く複合状態")
}

fn er(text: &str) -> Option<&'static str> {
    if keyword_of(text) == "subgraph" {
        return Some("subgraph");
    }
    if text.contains(":::") {
        return Some("関係の行の :::");
    }
    if text.matches('`').count() >= 2 {
        return Some("バッククォートで囲んだ名前");
    }
    if text.contains('{') && text.ends_with('}') {
        return Some("1 行の属性ブロック");
    }
    // 関係は最初の `:` より前にある（ラベルの文章は見ない）
    let relation = text.split(':').next().unwrap_or(text);
    // `A only one to zero or more B`・`A 1 to zero or more B`
    if relation.contains(" to ") && relation.split_whitespace().count() >= 5 {
        return Some("語で書く関係");
    }
    // `A 1--1 B`・`A u--o{ B`
    relation
        .split_whitespace()
        .any(|w| {
            let rest = w
                .strip_prefix(['1', 'u'])
                .map(|r| r.trim_start_matches('+'));
            rest.is_some_and(|r| ["--", "..", ".-", "-."].iter().any(|l| r.starts_with(l)))
        })
        .then_some("数字・u で書く多重度")
}

fn gantt(text: &str, message: &str) -> Option<&'static str> {
    if keyword_of(text) == "weekday" {
        return Some("weekday");
    }
    // mermaid の dateFormat の既定は YYYY-MM-DD なので、省いても正しい
    if message.contains("`dateFormat") {
        return Some("dateFormat の省略");
    }
    // `リリース : milestone, after a, 0d`
    text.rsplit(',')
        .next()
        .map(trim_line)
        .and_then(|d| d.strip_prefix('0'))
        .is_some_and(|unit| matches!(unit, "d" | "h" | "m" | "s" | "w"))
        .then_some("長さ 0 のタスク")
}

/// `at` 番目の行が、前の行で開いて後の行で閉じる括弧の中にあるか。全体で開きと閉じの数が合わなければ
/// 閉じ忘れなので、書き間違いのまま残す
fn in_multiline_brackets(body: &[&str], at: usize) -> bool {
    let depth = |lines: &[&str]| {
        lines
            .iter()
            .flat_map(|t| t.chars())
            .fold(0i64, |n, c| match c {
                '(' | '[' | '{' => n + 1,
                ')' | ']' | '}' => n - 1,
                _ => n,
            })
    };
    depth(&body[..at]) > 0 && depth(body) == 0
}

#[cfg(test)]
mod tests {
    use crate::{Error, Options, render_svg};

    fn error(source: &str) -> Error {
        render_svg(source, &Options::default()).unwrap_err()
    }

    /// mermaid が受け付ける書き方（`tests/corpus/fallback/` の例）は未対応として返す。
    /// ここでは、よく似た書き間違いが書き間違いのまま残ることを確かめる
    #[test]
    fn 似た書き間違いは構文エラーのまま() {
        for source in [
            // 引用符の閉じ忘れ（全体で奇数個）
            "flowchart TD\n  A[\"開始] --> B\n  B --> C\n",
            // メッセージの文章の中の ()・| は矢印ではない
            "sequenceDiagram\n  A-B: call()\n",
            "sequenceDiagram\n  A B: a|/b\n",
            // ラベルの文章の中の to は関係ではない
            "erDiagram\n  A ||-o{ B : from a to b or c d\n",
            "erDiagram\n  A 11 B : x\n",
            "classDiagram\n  class A[\"ラ ベル]\n",
            "stateDiagram-v2\n  A -> B\n",
            "gantt\n  dateFormat YYYY-MM-DD\n  設計 : 2024-01-01, 10x\n",
        ] {
            let e = error(source);
            assert!(!e.is_unsupported(), "{source}\n→ {e}");
        }
    }

    /// コメントの中の引用符・括弧は数えない（PR #156 のレビュー指摘）
    #[test]
    fn コメントの中の引用符と括弧で判定が変わらない() {
        // 書き間違いは、引用符を含むコメントがあっても書き間違いのまま
        let e = error("flowchart TD\n    %% \"A\n    A[開始 --> B\n    %% B\"\n");
        assert!(!e.is_unsupported(), "{e}");
        let e = error("mindmap\n  %% (\n  A\n  B\n  %% )\n");
        assert!(!e.is_unsupported(), "{e}");
        let e = error("%%{init: {\"a\": 1}}%%\nflowchart TD\n    %% \"\n    A[\"開始] --> B\n");
        assert!(!e.is_unsupported(), "{e}");
        // 正しい複数行の文字列は、引用符が 1 つのコメントがあっても未対応のまま
        let e = error("flowchart TD\n    %% \"\n    A[\"1 行目\n    2 行目\"] --> B\n");
        assert!(e.is_unsupported(), "{e}");
        let e = error(
            "---\ntitle: 5\" の画面\n---\nflowchart TD\n    A[\"1 行目\n    2 行目\"] --> B\n",
        );
        assert!(e.is_unsupported(), "{e}");
    }

    /// 空の図は、前後にコメントや空行があっても未対応のまま（PR #156 のレビュー指摘）
    #[test]
    fn 空の図はコメントと空行があっても未対応() {
        for header in ["gantt", "pie", "timeline", "packet", "packet-beta"] {
            for source in [
                format!("{header}\n"),
                format!("{header}\n%% コメント\n"),
                format!("{header}\n\n\n"),
                format!("%% コメント\n{header}\n"),
                format!("---\ntitle: 題\n---\n\n{header}\n\n%% コメント\n"),
            ] {
                let e = error(&source);
                assert!(e.is_unsupported(), "{source:?}: {e}");
            }
        }
    }

    #[test]
    fn 未対応に分けても行番号を保つ() {
        let e = error("sequenceDiagram\n  A->>B: x\n  accTitle: 題\n");
        assert_eq!(e.to_string(), "3 行目: 未対応の構文 `accTitle / accDescr`");
    }
}
