//! `hebesu` — 日本語の文章の表記ゆれを検査するコマンド。
//!
//! 検査の規則はライブラリの hebesu にあり、ここは次のことだけを行う:
//!
//! - 対象のファイルを集める（`files.rs`）
//! - 検査する文章を取り出す（`text.rs`。Markdown はコード・URL などを除く）
//! - 設定 `hebesu.toml` を読む（`config.rs`）
//! - 報告と自動修正（`check.rs`）
//!
//! 終了コード: 0 = ゆれなし / 1 = ゆれあり（`--fix` では直せずに残ったもの）/ 2 = 実行エラー

#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::disallowed_methods))]

mod check;
mod config;
mod files;
mod text;

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;

/// 日本語の文章の表記ゆれを検査する
#[derive(Parser)]
#[command(name = "hebesu", version, about, long_about = None)]
struct Cli {
    /// 検査するファイルかディレクトリ。ディレクトリは中の .md / .markdown / .txt を読む
    #[arg(default_value = ".")]
    paths: Vec<PathBuf>,
    /// 直せるゆれを、ファイルに書き戻して直す
    #[arg(long)]
    fix: bool,
    /// 設定ファイル（省略すると、今のディレクトリの hebesu.toml。無ければ既定の設定）
    #[arg(long, value_name = "FILE")]
    config: Option<PathBuf>,
}

fn main() -> ExitCode {
    // clap の書き方の誤りの終了コードも 2
    let cli = Cli::parse();
    match run(&cli) {
        Ok(code) => code,
        Err(e) => {
            note(format!("エラー: {e:#}"));
            ExitCode::from(2)
        }
    }
}

/// 標準エラー出力に 1 行出す。読み手が先に閉じていても止まらない（`eprintln!` は panic する）
fn note(line: impl std::fmt::Display) {
    let _ = writeln!(std::io::stderr(), "{line}");
}

fn run(cli: &Cli) -> anyhow::Result<ExitCode> {
    let config = config::load(cli.config.as_deref())?;
    let targets = files::collect(&cli.paths)?;
    let mut documents = check::read(targets)?;
    if cli.fix {
        let (fixed, files) = check::fix(&mut documents, &config)?;
        note(format!("{fixed} 件を直しました（{files} ファイル）"));
    }
    let reports = check::check(&documents, &config);
    let mut out = std::io::stdout().lock();
    for r in &reports {
        let line = format!(
            "{}:{}:{}: warning[{}] {}\n",
            r.path.display(),
            r.line,
            r.col,
            r.finding.rule.name(),
            r.finding.message
        );
        match out.write_all(line.as_bytes()) {
            // 読み手が先に閉じた（`hebesu | head`）。終了コードは検査の結果のまま
            Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => break,
            other => other?,
        }
    }
    if reports.is_empty() {
        note(format!("問題ありません（{} ファイル）", documents.len()));
        return Ok(ExitCode::SUCCESS);
    }
    note(format!(
        "表記ゆれ {} 件（{} ファイルを検査）",
        reports.len(),
        documents.len()
    ));
    let kept = reports
        .iter()
        .filter(|r| r.finding.suggestion.is_some())
        .count();
    if cli.fix && kept > 0 {
        note(format!(
            "うち {kept} 件は、直すと Markdown の構造（強調・リンク・見出しのアンカーなど）が変わるので残しました。手で直してください"
        ));
    }
    Ok(ExitCode::from(1))
}
