//! 設定ファイル `hebesu.toml`
//!
//! ```toml
//! # 正しい表記 = ゆれの一覧（setoka.toml の [lint.terms] と同じ書き方）
//! [terms]
//! "サーバー" = ["サーバ"]
//!
//! # 使わないルール
//! [rules]
//! katakana-choon = false
//! ```

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, bail};
use hebesu::Rule;
use kabosu::{
    Decode, DecodeContext, DecodeOptions, DiagnosticCode, Node, TableDecoder, UnknownKeys,
};

const FILE_NAME: &str = "hebesu.toml";

const RULES: [Rule; 4] = [
    Rule::FullwidthAlphanumeric,
    Rule::HalfwidthKana,
    Rule::KatakanaChoon,
    Rule::TermVariant,
];

#[derive(Debug, Default)]
pub struct Config {
    /// 正しい表記 → ゆれの一覧
    pub terms: BTreeMap<String, Vec<String>>,
    /// `false` を書いたルール
    disabled: Vec<Rule>,
}

impl Config {
    pub fn enabled(&self, rule: Rule) -> bool {
        !self.disabled.contains(&rule)
    }
}

impl Decode for Config {
    fn decode(node: &Node, cx: &mut DecodeContext<'_>) -> Option<Self> {
        let mut d = TableDecoder::new(node, cx)?;
        let terms = d.optional("terms");
        let rules: Option<Rules> = d.optional("rules");
        d.finish();
        Some(Self {
            terms: terms.unwrap_or_default(),
            disabled: rules.map(|r| r.0).unwrap_or_default(),
        })
    }
}

/// `[rules]`（ルールの名前 → 使うか）。中身は使わないルール
struct Rules(Vec<Rule>);

impl Decode for Rules {
    fn decode(node: &Node, cx: &mut DecodeContext<'_>) -> Option<Self> {
        let mut d = TableDecoder::new(node, cx)?;
        let mut disabled = Vec::new();
        for rule in RULES {
            if d.optional::<bool>(rule.name()) == Some(false) {
                disabled.push(rule);
            }
        }
        d.finish();
        Some(Self(disabled))
    }
}

/// `--config` のファイルか、今のディレクトリの `hebesu.toml` を読む。後者は無くてよい
pub fn load(path: Option<&Path>) -> anyhow::Result<Config> {
    let file = path.unwrap_or(Path::new(FILE_NAME));
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) if path.is_none() && e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Config::default());
        }
        Err(e) => {
            return Err(e)
                .with_context(|| format!("設定ファイル {} を読み込めません", file.display()));
        }
    };
    parse(&text, &file.display().to_string())
}

fn parse(text: &str, file: &str) -> anyhow::Result<Config> {
    let at = |offset: usize| {
        let p = kabosu::line_col_of(text, offset);
        format!("{file}:{}:{}", p.line, p.col)
    };
    // 知らないキーは誤りにする（書き間違えた設定が黙って無視されないように）
    let mut options = DecodeOptions::default();
    options.unknown_keys = UnknownKeys::Deny;
    let report = match kabosu::from_str_with_options::<Config>(text, options) {
        Ok(report) => report,
        Err(e) => bail!("{}: TOML として読めません: {e}", at(e.span().start)),
    };
    if report.has_errors() {
        let problems: Vec<String> = report
            .diagnostics()
            .iter()
            .map(|d| {
                let what = match d.code() {
                    DiagnosticCode::UnknownKey { .. } => "知らないキーです".to_string(),
                    DiagnosticCode::TypeMismatch { .. } => {
                        format!("型が違います（{}）", d.message())
                    }
                    _ => d.message().to_string(),
                };
                format!("{}: `{}`: {what}", at(d.span().start), d.key_path())
            })
            .collect();
        bail!("設定ファイルに誤りがあります\n{}", problems.join("\n"));
    }
    Ok(report.into_parts().0.unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 用語辞書とルールを読む() {
        let c = parse(
            "[terms]\n\"サーバー\" = [\"サーバ\", \"鯖\"]\n\n[rules]\nkatakana-choon = false\nterm-variant = true\n",
            "hebesu.toml",
        )
        .unwrap();
        assert_eq!(c.terms["サーバー"], ["サーバ", "鯖"]);
        assert!(!c.enabled(Rule::KatakanaChoon));
        assert!(c.enabled(Rule::TermVariant) && c.enabled(Rule::HalfwidthKana));
        assert!(parse("", "hebesu.toml").unwrap().terms.is_empty());
    }

    #[test]
    fn 誤りは位置とキーを添える() {
        for (text, expected) in [
            (
                "[rules]\nkatakana = false\n",
                "x.toml:2:1: `rules.katakana`: 知らないキー",
            ),
            ("[term]\n", "`term`: 知らないキー"),
            ("[terms]\n\"サーバー\" = \"サーバ\"\n", "x.toml:2:"),
            ("[terms\n", "x.toml:1:"),
        ] {
            let e = parse(text, "x.toml").unwrap_err().to_string();
            assert!(e.contains(expected), "{text}\n→ {e}");
        }
    }
}
