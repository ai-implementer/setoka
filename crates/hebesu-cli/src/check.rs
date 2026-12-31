//! 検査と自動修正

use std::ops::Range;
use std::path::Path;

use anyhow::{Context, bail};
use hebesu::{ChoonTally, Finding, Rule};

use crate::config::Config;
use crate::files::{self, Target};
use crate::text::{self, Outline};

/// 直した結果が別のゆれになることがあるので、直すものが無くなるまで繰り返す。その上限
const MAX_ROUNDS: usize = 10;

/// 読み込んだファイル
pub struct Document {
    target: Target,
    source: String,
}

/// 見つけたゆれ 1 件（`line`・`col` は 1 始まり。`col` は文字数）
pub struct Report<'a> {
    pub path: &'a Path,
    pub line: usize,
    pub col: usize,
    pub finding: Finding,
}

pub fn read(targets: Vec<Target>) -> anyhow::Result<Vec<Document>> {
    targets
        .into_iter()
        .map(|target| {
            let source = std::fs::read_to_string(&target.real)
                .with_context(|| format!("{} を読み込めません", target.shown.display()))?;
            Ok(Document { target, source })
        })
        .collect()
}

/// すべてのファイルを検査する（ファイルの順・位置の順）
pub fn check<'a>(documents: &'a [Document], config: &Config) -> Vec<Report<'a>> {
    documents
        .iter()
        .zip(find(documents, config))
        .flat_map(|(doc, findings)| {
            let lines = text::line_starts(&doc.source);
            findings.into_iter().map(move |finding| {
                let line = lines.partition_point(|&start| start <= finding.range.start);
                let head = &doc.source[lines[line - 1]..finding.range.start];
                Report {
                    path: &doc.target.shown,
                    line,
                    col: head.chars().count() + 1,
                    finding,
                }
            })
        })
        .collect()
}

/// ファイルごとのゆれ。範囲はファイルの先頭からのバイト。長音符のゆれは全部のファイルで多数派を決める
fn find(documents: &[Document], config: &Config) -> Vec<Vec<Finding>> {
    let mut found: Vec<Vec<Finding>> = Vec::new();
    let mut tally = ChoonTally::new();
    for (i, doc) in documents.iter().enumerate() {
        let mut here = Vec::new();
        for range in ranges(doc) {
            let part = &doc.source[range.clone()];
            // 辞書を先にする。同じ範囲に候補が 2 つあるとき（`"データベース" = ["ＤＢ"]`）は、先のものを当てる
            if config.enabled(Rule::TermVariant) {
                here.extend(shift(
                    hebesu::term_variants(part, &config.terms),
                    range.start,
                ));
            }
            if config.enabled(Rule::FullwidthAlphanumeric) {
                here.extend(shift(hebesu::fullwidth_alphanumeric(part), range.start));
            }
            if config.enabled(Rule::HalfwidthKana) {
                here.extend(shift(hebesu::halfwidth_kana(part), range.start));
            }
            if config.enabled(Rule::KatakanaChoon) {
                tally.add(part, (i, range.start));
            }
        }
        found.push(here);
    }
    for ((i, start), finding) in tally.finish() {
        found[i].extend(shift(vec![finding], start));
    }
    for here in &mut found {
        here.sort_by_key(|f| (f.range.start, f.range.end));
    }
    found
}

fn ranges(doc: &Document) -> Vec<Range<usize>> {
    if is_markdown(doc) {
        text::markdown_ranges(&doc.source)
    } else {
        text::prose(
            &doc.source,
            0..doc.source.len(),
            &text::url_ranges(&doc.source, &Default::default()),
        )
    }
}

/// リンクを指定されたら、指す先の名前も見る（`README -> README.md` を素のテキストとして直すと、コードまで直る）
fn is_markdown(doc: &Document) -> bool {
    files::is_markdown(&doc.target.shown) || files::is_markdown(&doc.target.real)
}

/// 文章の中の範囲を、ファイルの先頭からの範囲にする
fn shift(findings: Vec<Finding>, start: usize) -> impl Iterator<Item = Finding> {
    findings.into_iter().map(move |mut f| {
        f.range = f.range.start + start..f.range.end + start;
        f
    })
}

/// 直せるゆれを直して書き戻す。（直した件数, 書き換えたファイルの数）を返し、`documents` も直した後の
/// 中身にする。候補の無いゆれ（長音符の多数派が決まらないもの）と、直すと Markdown の
/// 構造が変わるもの（[`Outline`]）は残る
pub fn fix(documents: &mut [Document], config: &Config) -> anyhow::Result<(usize, usize)> {
    let before: Vec<String> = documents.iter().map(|d| d.source.clone()).collect();
    let mut fixed = 0;
    for round in 0.. {
        let found = find(documents, config);
        let mut applied = 0;
        for (doc, findings) in documents.iter_mut().zip(found) {
            applied += apply(doc, &findings);
        }
        if applied == 0 {
            break;
        }
        // 直した結果を書く前に止める（辞書の書き方しだいで、直すたびに長くなる）
        if round == MAX_ROUNDS {
            bail!(
                "{MAX_ROUNDS} 回直しても、直すものが無くなりません。用語辞書の表記が互いを指していないか確かめてください（ファイルは変えていません）"
            );
        }
        fixed += applied;
    }
    let mut written = 0;
    for (doc, before) in documents.iter().zip(&before) {
        if doc.source == *before {
            continue;
        }
        match kunenbo::rewrite_file(&doc.target.real, before, &doc.source)
            .with_context(|| failed(doc, "に書き込めません", written))?
        {
            kunenbo::RewriteOutcome::Rewritten => written += 1,
            kunenbo::RewriteOutcome::Changed => bail!(failed(
                doc,
                "は読み込んだ後に変更されています。書き込みを中止しました（もう一度実行してください）",
                written
            )),
        }
    }
    Ok((fixed, written))
}

/// 書き込みの失敗の説明。先に書き換えたファイルがあれば、その数も知らせる
fn failed(doc: &Document, what: &str, written: usize) -> String {
    let mut text = format!("{} {what}", doc.target.shown.display());
    if written > 0 {
        text.push_str(&format!("（先に {written} ファイルを書き換えました）"));
    }
    text
}

/// 見つけたゆれを候補で置き換え、直した件数を返す
fn apply(doc: &mut Document, findings: &[Finding]) -> usize {
    let edits: Vec<Edit> = findings
        .iter()
        .filter_map(|f| Some((f.range.clone(), f.suggestion.as_deref()?)))
        .collect();
    if edits.is_empty() {
        return 0;
    }
    let before = is_markdown(doc).then(|| Outline::new(&doc.source, &doc.target.real));
    let keeps = |new: &str, edits: &[Edit]| {
        before
            .as_ref()
            .is_none_or(|b| b.with(edits) == Outline::new(new, &doc.target.real).with(&[]))
    };
    let (new, applied) = apply_edits(&doc.source, edits, &keeps);
    doc.source = new;
    applied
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
    use std::collections::BTreeMap;

    use super::*;

    /// `setoka lint --fix` と同じ結果になる（例は setoka-core のテストと共有する）
    #[test]
    fn setoka_lint_と共通の例で同じ結果になる() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/markdown");
        let read = |name: String| std::fs::read_to_string(dir.join(name)).unwrap();
        let mut config = Config::default();
        config.terms = BTreeMap::from(
            [
                ("サーバー", "サーバ"),
                ("Copyright", "copy"),
                ("アンプ", "amp"),
                ("図", "fig"),
                ("データベース", "ＤＢ"),
            ]
            .map(|(k, v)| (k.to_string(), vec![v.to_string()])),
        );
        let mut checked = 0;
        for entry in std::fs::read_dir(&dir).unwrap() {
            let file = entry.unwrap().file_name().into_string().unwrap();
            let Some(name) = file.strip_suffix(".report.txt") else {
                continue;
            };
            let mut documents = [Document {
                target: Target {
                    shown: "a.md".into(),
                    real: "a.md".into(),
                },
                source: read(format!("{name}.md")),
            }];
            let report: Vec<String> = check(&documents, &config)
                .iter()
                .map(|r| {
                    let fix = r.finding.suggestion.as_deref().unwrap_or("-");
                    format!("{} {} {fix}", r.line, r.finding.rule.name())
                })
                .collect();
            let expected = read(file.clone());
            assert_eq!(report, expected.lines().collect::<Vec<_>>(), "{name}");
            while {
                let findings = find(&documents, &config).remove(0);
                apply(&mut documents[0], &findings) > 0
            } {}
            assert_eq!(
                documents[0].source,
                read(format!("{name}.fixed.md")),
                "{name}"
            );
            checked += 1;
        }
        assert!(checked >= 5, "例が見つからない");
    }
}
