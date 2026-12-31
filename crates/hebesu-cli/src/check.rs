//! 検査と自動修正

use std::ops::Range;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use hebesu::{ChoonTally, Finding, Rule};

use crate::config::Config;
use crate::{files, text};

/// 直した結果が別のゆれになることがあるので、直すものが無くなるまで繰り返す。その上限
const MAX_ROUNDS: usize = 10;

/// 読み込んだファイル
pub struct Document {
    path: PathBuf,
    source: String,
}

/// 見つけたゆれ 1 件（`line`・`col` は 1 始まり。`col` は文字数）
pub struct Report<'a> {
    pub path: &'a Path,
    pub line: usize,
    pub col: usize,
    pub finding: Finding,
}

pub fn read(paths: &[PathBuf]) -> anyhow::Result<Vec<Document>> {
    paths
        .iter()
        .map(|path| {
            let source = std::fs::read_to_string(path)
                .with_context(|| format!("{} を読み込めません", path.display()))?;
            Ok(Document {
                path: path.clone(),
                source,
            })
        })
        .collect()
}

/// すべてのファイルを検査する（ファイルの順・位置の順）
pub fn check<'a>(documents: &'a [Document], config: &Config) -> Vec<Report<'a>> {
    documents
        .iter()
        .zip(find(documents, config))
        .flat_map(|(doc, findings)| {
            findings.into_iter().map(|finding| {
                let at = kabosu::line_col_of(&doc.source, finding.range.start);
                Report {
                    path: &doc.path,
                    line: at.line,
                    col: at.col,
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
            if config.enabled(Rule::FullwidthAlphanumeric) {
                here.extend(shift(hebesu::fullwidth_alphanumeric(part), range.start));
            }
            if config.enabled(Rule::HalfwidthKana) {
                here.extend(shift(hebesu::halfwidth_kana(part), range.start));
            }
            if config.enabled(Rule::TermVariant) {
                here.extend(shift(
                    hebesu::term_variants(part, &config.terms),
                    range.start,
                ));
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
    if files::is_markdown(&doc.path) {
        text::markdown_ranges(&doc.source)
    } else {
        std::iter::once(0..doc.source.len()).collect()
    }
}

/// 文章の中の範囲を、ファイルの先頭からの範囲にする
fn shift(findings: Vec<Finding>, start: usize) -> impl Iterator<Item = Finding> {
    findings.into_iter().map(move |mut f| {
        f.range = f.range.start + start..f.range.end + start;
        f
    })
}

/// 直せるゆれを直して書き戻す。（直した件数, 書き換えたファイルの数）を返し、`documents` も直した後の
/// 中身にする。候補の無いゆれ（長音符の多数派が決まらないもの）は残る
pub fn fix(documents: &mut [Document], config: &Config) -> anyhow::Result<(usize, usize)> {
    let before: Vec<String> = documents.iter().map(|d| d.source.clone()).collect();
    let mut fixed = 0;
    for _ in 0..MAX_ROUNDS {
        let mut round = 0;
        let found = find(documents, config);
        for (doc, findings) in documents.iter_mut().zip(found) {
            round += apply(&mut doc.source, &findings);
        }
        if round == 0 {
            break;
        }
        fixed += round;
    }
    let mut written = 0;
    for (doc, before) in documents.iter().zip(&before) {
        if doc.source == *before {
            continue;
        }
        // リンクを指定されたら、リンクを残して指す先のファイルを書き換える
        let path = doc
            .path
            .canonicalize()
            .with_context(|| format!("{} を読み込めません", doc.path.display()))?;
        match kunenbo::rewrite_file(&path, before, &doc.source)
            .with_context(|| format!("{} に書き込めません", doc.path.display()))?
        {
            kunenbo::RewriteOutcome::Rewritten => written += 1,
            kunenbo::RewriteOutcome::Changed => bail!(
                "{} は読み込んだ後に変更されています。書き込みを中止しました（もう一度実行してください）",
                doc.path.display()
            ),
        }
    }
    Ok((fixed, written))
}

/// 候補で置き換える。後ろから置き換え、置き換えた範囲と重なるものは飛ばす（次の回で見つけ直す）
fn apply(source: &mut String, findings: &[Finding]) -> usize {
    let mut edits: Vec<(&Range<usize>, &str)> = findings
        .iter()
        .filter_map(|f| Some((&f.range, f.suggestion.as_deref()?)))
        .collect();
    edits.sort_by_key(|(r, _)| std::cmp::Reverse((r.start, r.end)));
    let mut limit = usize::MAX;
    let mut applied = 0;
    for (range, suggestion) in edits {
        if range.end > limit {
            continue;
        }
        source.replace_range(range.clone(), suggestion);
        limit = range.start;
        applied += 1;
    }
    applied
}
