//! 文書の中の `$ref` の検査（[`crate::check`] の一部。v0.24 Phase 118）。
//!
//! 読み込んだ文書（メインと、`$ref` で届く別ファイル）の `$ref` をすべてたどり、次の 2 つを報告する。
//!
//! - **指す先が無い** — `#/components/schemas/Nope`・`common.yaml#/Nope`、基準のディレクトリの外を指すパス
//! - **定義に行き着かない循環** — `A` の中身が `B` への `$ref`、`B` の中身が `A` への `$ref`。
//!   `Node` の子が `Node` を指すような再帰の定義は正しい書き方なので報告しない
//!
//! 呼び出し側は直すべき誤りとして扱う（[`crate::Issue::fatal`]）ので、正しい文書を報告しないことを優先し、
//! 参照かどうか決められないものは見ない:
//!
//! - 例や既定値の中の `$ref`（`example`・`const`・`enum`・`default`・配列の `examples`・Example Object の
//!   `value`・`x-` の拡張）。データの一部で、参照ではない
//! - `$anchor` を指す参照（`#User`）とリモートの参照（対応していない）
//! - 文書の途中に `$id` があるスキーマの中（`#/…` の基準が `$id` のスキーマに変わる）

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::Issue;
use crate::render::{DocSet, Located, locate, pointer_escape, ref_str};

/// 値が「名前 → 中身」の表になるキー。表の中のキーは利用者が付けた名前なので、`default` や `x-…` でも
/// 特別扱いしない（`responses` の `default`・`headers` の `x-rate-limit` など）
const NAME_MAPS: &[&str] = &[
    "properties",
    "patternProperties",
    "dependentSchemas",
    "definitions",
    "$defs",
    "schemas",
    "responses",
    "parameters",
    "requestBodies",
    "headers",
    "securitySchemes",
    "securityDefinitions",
    "links",
    "callbacks",
    "pathItems",
    "webhooks",
    "content",
    "encoding",
    "examples",
];

/// 値がデータで、中の `$ref` が参照ではないキー
const DATA_KEYS: &[&str] = &["example", "const", "enum", "default", "value"];

/// `$ref` 1 か所（文書キー・その `$ref` を持つオブジェクトのポインタ・書かれた文字列）
struct RefSite<'a> {
    doc: &'a str,
    pointer: String,
    target: &'a str,
}

/// 読み込んだ文書の `$ref` を検査する。同じ文書の同じ参照は 1 回だけ、循環は 1 つにつき 1 回だけ報告する
pub(crate) fn check(docs: &DocSet, main_key: &str) -> Vec<Issue> {
    let mut sites = Vec::new();
    // HashMap の順序は不定なので、メイン文書・ほかの文書（パスの順）に並べる
    let mut keys: Vec<&String> = docs.docs.keys().collect();
    keys.sort_by_key(|k| (k.as_str() != main_key, k.as_str()));
    for key in keys {
        walk(key, &docs.docs[key], String::new(), false, &mut sites);
    }

    // (文書, 参照の文字列) → 最初に出てきた場所
    let mut missing: BTreeMap<(&str, &str), ()> = BTreeMap::new();
    let mut looped: BTreeSet<(String, String)> = BTreeSet::new();
    let mut issues = Vec::new();
    for site in &sites {
        let place = place(site, main_key);
        match locate(docs, site.doc, site.target) {
            Located::Unresolved => {
                if missing.insert((site.doc, site.target), ()).is_none() {
                    issues.push(fatal(format!(
                        "$ref {} の指す先がありません（{place}）",
                        site.target
                    )));
                }
            }
            // パスの正規化の失敗（基準のディレクトリの外など）。ファイルの読み込みの失敗は
            // check の本体が報告する
            Located::BadPath(reason) => {
                if missing.insert((site.doc, site.target), ()).is_none() {
                    issues.push(fatal(format!(
                        "$ref の解決に失敗しました: {reason}（{place}）"
                    )));
                }
            }
            Located::Found {
                doc,
                pointer,
                value,
            } => {
                let start = (doc, pointer);
                if let Some(members) = endless(docs, start, value)
                    && !members.iter().any(|m| looped.contains(m))
                {
                    issues.push(fatal(format!(
                        "$ref {} は循環していて、定義に行き着きません（{place}）",
                        site.target
                    )));
                    looped.extend(members);
                }
            }
            Located::Unsupported | Located::FailedFile(_) => {}
        }
    }
    issues
}

fn fatal(message: String) -> Issue {
    Issue {
        message,
        fatal: true,
    }
}

/// 報告に添える場所（`場所: #/paths/~1users/get/…`。別ファイルならパスも）
fn place(site: &RefSite<'_>, main_key: &str) -> String {
    let doc = if site.doc == main_key { "" } else { site.doc };
    format!("場所: {doc}#{}", site.pointer)
}

/// `start` から `$ref` だけをたどって循環するなら、循環の要素を返す（定義に行き着けば `None`）
fn endless(docs: &DocSet, start: (String, String), value: &Value) -> Option<Vec<(String, String)>> {
    let mut trail = vec![start];
    let mut cur = value;
    while let Some(r) = ref_str(cur) {
        let base = &trail.last().expect("start を入れてある").0;
        let Located::Found {
            doc,
            pointer,
            value,
        } = locate(docs, base, r)
        else {
            // 途中で切れているのは、その参照の場所で報告する
            return None;
        };
        let next = (doc, pointer);
        if let Some(i) = trail.iter().position(|seen| *seen == next) {
            return Some(trail.split_off(i));
        }
        trail.push(next);
        cur = value;
    }
    None
}

/// `v` の中の `$ref` を文書順に集める。`names` は `v` が「名前 → 中身」の表か
fn walk<'a>(doc: &'a str, v: &'a Value, pointer: String, names: bool, out: &mut Vec<RefSite<'a>>) {
    match v {
        Value::Object(map) => {
            if !names {
                if !pointer.is_empty() && map.get("$id").is_some_and(Value::is_string) {
                    return;
                }
                if let Some(target) = ref_str(v) {
                    out.push(RefSite {
                        doc,
                        pointer: pointer.clone(),
                        target,
                    });
                }
            }
            for (key, child) in map {
                if !names && is_data(key, child) {
                    continue;
                }
                let child_names = !names && NAME_MAPS.contains(&key.as_str()) && child.is_object();
                let at = format!("{pointer}/{}", pointer_escape(key));
                walk(doc, child, at, child_names, out);
            }
        }
        Value::Array(items) => {
            for (i, child) in items.iter().enumerate() {
                walk(doc, child, format!("{pointer}/{i}"), false, out);
            }
        }
        _ => {}
    }
}

/// `key` の値がデータか（中の `$ref` を参照とみなさない）
fn is_data(key: &str, value: &Value) -> bool {
    DATA_KEYS.contains(&key)
        || key.starts_with("x-")
        // JSON Schema の `examples` は値の配列。OpenAPI の `examples` は名前の表で、`$ref` を書ける
        || (key == "examples" && value.is_array())
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use crate::{NoFiles, SpecFiles, SpecKind};

    struct MapFiles(HashMap<&'static str, &'static str>);

    impl SpecFiles for MapFiles {
        fn read(&self, rel: &str) -> Result<String, String> {
            self.0
                .get(rel)
                .map(|s| s.to_string())
                .ok_or_else(|| format!("{rel} が見つかりません"))
        }
    }

    fn schema(source: &str) -> Vec<String> {
        messages(SpecKind::JsonSchema, source, &NoFiles)
    }

    fn openapi(body: &str) -> Vec<String> {
        let source = format!("openapi: 3.0.3\ninfo: {{title: t, version: \"1\"}}\n{body}");
        messages(SpecKind::OpenApi, &source, &NoFiles)
    }

    fn messages(kind: SpecKind, source: &str, files: &dyn SpecFiles) -> Vec<String> {
        crate::check(kind, source, None, files)
            .into_iter()
            .map(|i| {
                assert!(i.fatal, "{}", i.message);
                i.message
            })
            .collect()
    }

    #[test]
    fn 指す先の無い参照を場所付きで_1_回だけ報告する() {
        let got = openapi(concat!(
            "paths:\n  /u:\n    get:\n      responses:\n",
            "        default: {$ref: \"#/components/responses/Err\"}\n",
            "components:\n  schemas:\n",
            "    A: {$ref: \"#/components/schemas/Nope\"}\n",
            "    B: {type: array, items: {$ref: \"#/components/schemas/Nope\"}}\n",
        ));
        assert_eq!(
            got,
            [
                "$ref #/components/responses/Err の指す先がありません\
                 （場所: #/paths/~1u/get/responses/default）",
                "$ref #/components/schemas/Nope の指す先がありません（場所: #/components/schemas/A）",
            ]
        );
    }

    #[test]
    fn 別ファイルの中の参照も見る() {
        let files = MapFiles(HashMap::from([(
            "common.yaml",
            "User: {type: object, properties: {a: {$ref: \"#/Address\"}}}\n",
        )]));
        let got = messages(
            SpecKind::JsonSchema,
            "properties:\n  u: {$ref: \"common.yaml#/User\"}\n  v: {$ref: \"common.yaml#/None\"}\n  w: {$ref: \"../x.yaml\"}\n",
            &files,
        );
        assert_eq!(got.len(), 3, "{got:?}");
        assert!(got[0].contains("common.yaml#/None の指す先"), "{got:?}");
        assert!(got[1].contains("ルートの外"), "{got:?}");
        assert!(
            got[2].contains("$ref #/Address") && got[2].contains("場所: common.yaml#/User/"),
            "{got:?}"
        );
    }

    #[test]
    fn 行き着かない循環だけを_1_回報告する() {
        // 再帰の定義は正しい
        assert!(
            schema(concat!(
                "$ref: \"#/$defs/Node\"\n$defs:\n",
                "  Node: {type: object, properties: {next: {$ref: \"#/$defs/Node\"}}}\n",
                "  Alias: {$ref: \"#/$defs/Node\"}\n",
            ))
            .is_empty()
        );
        let got = schema(concat!(
            "properties: {a: {$ref: \"#/$defs/A\"}}\n$defs:\n",
            "  A: {$ref: \"#/$defs/B\"}\n  B: {$ref: \"#/$defs/A\"}\n  Self: {$ref: \"#/$defs/Self\"}\n",
        ));
        assert_eq!(got.len(), 2, "{got:?}");
        assert!(got.iter().all(|m| m.contains("行き着きません")), "{got:?}");
    }

    #[test]
    fn 参照ではないものと対応していない参照は報告しない() {
        for source in [
            // データの中の $ref
            "example: {$ref: \"#/nope\"}\n",
            "default: {$ref: \"#/nope\"}\n",
            "const: {$ref: \"#/nope\"}\n",
            "enum: [{$ref: \"#/nope\"}]\n",
            "examples: [{$ref: \"#/nope\"}]\n",
            "x-note: {$ref: \"#/nope\"}\n",
            // `$ref` という名前のプロパティ
            "properties: {$ref: {type: string}}\n",
            // $anchor とリモート
            "$ref: \"#User\"\n",
            "$ref: \"https://example.com/a.json#/A\"\n",
            // 途中の $id は基準を変える
            "$defs:\n  A:\n    $id: https://example.com/a\n    properties: {x: {$ref: \"#/$defs/X\"}}\n    $defs: {X: {type: string}}\n",
            // 文書全体
            "properties: {child: {$ref: \"#\"}}\n",
        ] {
            assert_eq!(schema(source), Vec::<String>::new(), "{source}");
        }
        assert!(
            openapi("paths: {}\ncomponents:\n  examples:\n    E: {value: {$ref: \"#/nope\"}}\n")
                .is_empty()
        );
    }

    #[test]
    fn 名前の表の中では_default_や_x_から始まる名前も見る() {
        for body in [
            "components: {schemas: {default: {$ref: \"#/nope\"}}}\n",
            "components: {headers: {x-rate: {$ref: \"#/nope\"}}}\n",
            "components: {examples: {value: {$ref: \"#/nope\"}}}\n",
        ] {
            assert_eq!(openapi(body).len(), 1, "{body}");
        }
    }

    /// `$ref` は URI なので、`{`・日本語はパーセントエンコードして書ける
    #[test]
    fn パーセントエンコードした参照を解決する() {
        let source = concat!(
            "properties:\n  a: {$ref: \"#/$defs/%E4%BD%8F%E6%89%80\"}\n",
            "$defs:\n  住所: {type: object, properties: {郵便番号: {type: string}}}\n",
        );
        assert!(schema(source).is_empty());
        let html = crate::render(SpecKind::JsonSchema, source, None, &NoFiles).html;
        assert!(html.contains("郵便番号"), "{html}");
        assert!(!html.contains("未解決"), "{html}");
    }
}
