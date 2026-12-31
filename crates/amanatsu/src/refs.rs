//! 文書の中の `$ref` をたどる（v0.24 Phase 118）。別ファイルの読み込み（[`crate::render::load_documents`]）と、
//! [`crate::check`] の参照の検査が共有する。
//!
//! `$ref` を参照とみなすのは、仕様で参照を書ける場所（[`Node`] と [`Node::child`] の表）だけ。例や既定値・
//! `x-` の拡張・知らないキーの中身はデータなので見ない。別ファイルは、参照で届いた所だけをたどる。検査の結果は
//! 呼び出し側が直すべき誤りとして扱う（[`crate::Issue::fatal`]）ので、正しい文書を報告しないことを優先する
//! （以前はキーの名前で除く作りで、Swagger 2.0 の `examples` や、データの中の `$ref` から読んだファイルまで
//! 検査していた。PR #158 のレビュー指摘）。
//!
//! 検査が報告するもの:
//!
//! - **指す先が無い** — `#/components/schemas/Nope`・`common.yaml#/Nope`、基準のディレクトリの外を指すパス
//! - **定義に行き着かない循環** — `A` の中身が `B` への `$ref`、`B` の中身が `A` への `$ref`。
//!   `Node` の子が `Node` を指すような再帰の定義は正しい書き方なので報告しない
//!
//! `$anchor` を指す参照（`#User`）とリモートの参照は対応していないので見ない。文書の途中に `$id` があるスキーマの
//! 中は、参照の基準が `$id` に変わるので報告しない（[`RefSite::rebased`]）。描画は文書を基準に解決するので、
//! ファイルの読み込みのためにはたどる

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::Issue;
use crate::render::{DocSet, Located, locate, pointer_escape, ref_str};

/// 文書の中の位置の種類。どのキーの下に何があるか（[`Node::child`]）を決める
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Node {
    /// OpenAPI 3.x / Swagger 2.0 の文書全体
    Document,
    Components,
    PathItem,
    Operation,
    Parameter,
    RequestBody,
    Response,
    Header,
    MediaType,
    Encoding,
    Callback,
    Schema,
    /// `$ref` は書けるが、中に参照の無いもの（Example・Link・Security Scheme）
    Leaf,
}

/// キーの値の並び方
#[derive(Debug, Clone, Copy)]
enum Shape {
    /// 値が 1 つ（配列なら要素のそれぞれ）
    One,
    /// 利用者が付けた名前 → 値 の表。名前は `default` や `x-…` のこともある
    Named,
    /// 決まった形の名前 → 値 の表で、`x-` は拡張（`paths`・操作の `responses`）
    Patterned,
}

impl Node {
    /// この位置の `key` の値の並び方と種類。参照を含みえないキーは `None`
    fn child(self, key: &str) -> Option<(Shape, Node)> {
        use Shape::{Named, One, Patterned};
        Some(match (self, key) {
            (Node::Document, "paths") => (Patterned, Node::PathItem),
            (Node::Document, "webhooks") => (Named, Node::PathItem),
            (Node::Document, "components") => (One, Node::Components),
            // Swagger 2.0
            (Node::Document, "definitions") => (Named, Node::Schema),
            (Node::Document | Node::Components, "parameters") => (Named, Node::Parameter),
            (Node::Document | Node::Components, "responses") => (Named, Node::Response),
            (Node::Document, "securityDefinitions") => (Named, Node::Leaf),

            (Node::Components, "schemas") => (Named, Node::Schema),
            (Node::Components, "requestBodies") => (Named, Node::RequestBody),
            (Node::Components, "headers") => (Named, Node::Header),
            (Node::Components, "callbacks") => (Named, Node::Callback),
            (Node::Components, "pathItems") => (Named, Node::PathItem),
            (Node::Components, "mediaTypes") => (Named, Node::MediaType),
            (Node::Components, "examples" | "links" | "securitySchemes") => (Named, Node::Leaf),

            (Node::PathItem, "parameters") => (One, Node::Parameter),
            (
                Node::PathItem,
                "get" | "put" | "post" | "delete" | "options" | "head" | "patch" | "trace"
                | "query",
            ) => (One, Node::Operation),
            (Node::PathItem, "additionalOperations") => (Named, Node::Operation),

            (Node::Operation, "parameters") => (One, Node::Parameter),
            (Node::Operation, "requestBody") => (One, Node::RequestBody),
            (Node::Operation, "responses") => (Patterned, Node::Response),
            (Node::Operation, "callbacks") => (Named, Node::Callback),

            // `examples` は 3.x の Parameter・Header・Media Type では Example の表。Swagger 2.0 の Response の
            // `examples` は例のデータなので、ここに無い
            (Node::Parameter | Node::Header | Node::MediaType, "schema") => (One, Node::Schema),
            (Node::Parameter | Node::Header | Node::MediaType, "examples") => (Named, Node::Leaf),
            (Node::Parameter | Node::Header | Node::RequestBody | Node::Response, "content") => {
                (Named, Node::MediaType)
            }
            (Node::Response, "schema") => (One, Node::Schema),
            (Node::Response | Node::Encoding, "headers") => (Named, Node::Header),
            (Node::Response, "links") => (Named, Node::Leaf),
            (Node::MediaType, "itemSchema") => (One, Node::Schema),
            // `prefixEncoding`・`itemEncoding` と、Encoding の入れ子は 3.2 から
            (Node::MediaType | Node::Encoding, "encoding") => (Named, Node::Encoding),
            (Node::MediaType | Node::Encoding, "prefixEncoding" | "itemEncoding") => {
                (One, Node::Encoding)
            }

            (
                Node::Schema,
                "items"
                | "prefixItems"
                | "additionalItems"
                | "additionalProperties"
                | "unevaluatedItems"
                | "unevaluatedProperties"
                | "contains"
                | "propertyNames"
                | "contentSchema"
                | "allOf"
                | "anyOf"
                | "oneOf"
                | "not"
                | "if"
                | "then"
                | "else",
            ) => (One, Node::Schema),
            (
                Node::Schema,
                "properties" | "patternProperties" | "dependentSchemas" | "dependencies"
                | "definitions" | "$defs",
            ) => (Named, Node::Schema),
            _ => return None,
        })
    }
}

/// `$ref` 1 か所（文書キー・その `$ref` を持つオブジェクトのポインタ・書かれた文字列）
pub(crate) struct RefSite {
    pub(crate) doc: String,
    pub(crate) pointer: String,
    pub(crate) target: String,
    /// 指す先の種類（`$ref` を書いた場所の種類と同じ）
    pub(crate) node: Node,
    /// 途中に `$id` のあるスキーマの中（か、そこの参照だけで届いた所）にある。参照の基準を決められないので、
    /// 描画のためにファイルは読むが、検査では報告しない（PR #158 のレビュー指摘）
    pub(crate) rebased: bool,
}

/// たどった値（アドレスと種類）と、そのときの `rebased`。同じ値を 2 回たどらない。ただし、報告しない
/// （`rebased`）たどり方で先に届いた値は、報告するたどり方で届いたらもう 1 回たどる
#[derive(Default)]
pub(crate) struct Visited(HashMap<(usize, Node), bool>);

impl Visited {
    pub(crate) fn contains(&self, value: &Value, node: Node, rebased: bool) -> bool {
        let key = (std::ptr::from_ref(value).addr(), node);
        self.0.get(&key).is_some_and(|&seen| rebased || !seen)
    }

    /// 初めて（か、報告するたどり方で初めて）なら記録して `true`
    fn enter(&mut self, value: &Value, node: Node, rebased: bool) -> bool {
        let new = !self.contains(value, node, rebased);
        if new {
            self.0
                .insert((std::ptr::from_ref(value).addr(), node), rebased);
        }
        new
    }
}

/// たどり方。1 つの文書の中で変わらないもの（`doc`）と、集めた結果
struct Walk<'a> {
    doc: &'a str,
    visited: &'a mut Visited,
    out: Vec<RefSite>,
}

/// 文書 `doc` の `pointer` の値から、参照を書ける場所をたどって `$ref` を文書順に集める
pub(crate) fn collect(
    doc: &str,
    root: &Value,
    pointer: &str,
    node: Node,
    rebased: bool,
    visited: &mut Visited,
) -> Vec<RefSite> {
    let mut walk = Walk {
        doc,
        visited,
        out: Vec::new(),
    };
    if let Some(value) = root.pointer(pointer) {
        let rebased = rebased || is_rebased(root, pointer);
        walk.value(value, &mut pointer.to_string(), node, rebased);
    }
    walk.out
}

impl Walk<'_> {
    fn value(&mut self, value: &Value, path: &mut String, node: Node, rebased: bool) {
        match value {
            Value::Object(map) => {
                let rebased =
                    rebased || (node == Node::Schema && !path.is_empty() && has_id(value));
                if !self.visited.enter(value, node, rebased) {
                    return;
                }
                if let Some(target) = ref_str(value) {
                    self.out.push(RefSite {
                        doc: self.doc.to_string(),
                        pointer: path.clone(),
                        target: target.to_string(),
                        node,
                        rebased,
                    });
                }
                // Callback は「式 → Path Item」の表そのもの
                if node == Node::Callback {
                    self.names(map, path, Shape::Patterned, Node::PathItem, rebased);
                    return;
                }
                for (key, child) in map {
                    let Some((shape, child_node)) = node.child(key) else {
                        continue;
                    };
                    let len = path.len();
                    push(path, key);
                    match (shape, child) {
                        (Shape::One, _) => self.value(child, path, child_node, rebased),
                        (_, Value::Object(names)) => {
                            self.names(names, path, shape, child_node, rebased);
                        }
                        _ => {}
                    }
                    path.truncate(len);
                }
            }
            Value::Array(items) => {
                for (i, child) in items.iter().enumerate() {
                    let len = path.len();
                    push(path, &i.to_string());
                    self.value(child, path, node, rebased);
                    path.truncate(len);
                }
            }
            _ => {}
        }
    }

    /// 「名前 → 値」の表の値をそれぞれたどる
    fn names(
        &mut self,
        names: &serde_json::Map<String, Value>,
        path: &mut String,
        shape: Shape,
        node: Node,
        rebased: bool,
    ) {
        for (name, value) in names {
            // 拡張と、Callback の表の `$ref`（文字列なので value は何もしない）は値ではない
            if matches!(shape, Shape::Patterned) && name.starts_with("x-") {
                continue;
            }
            let len = path.len();
            push(path, name);
            self.value(value, path, node, rebased);
            path.truncate(len);
        }
    }
}

fn push(path: &mut String, key: &str) {
    path.push('/');
    path.push_str(&pointer_escape(key));
}

fn has_id(value: &Value) -> bool {
    value.get("$id").is_some_and(Value::is_string)
}

/// `pointer` の値が、文書の途中の `$id` を持つスキーマの中（それ自身を含む）にあるか。
/// そこに書かれた参照の基準は、文書ではなく `$id` のスキーマになる
fn is_rebased(root: &Value, pointer: &str) -> bool {
    pointer
        .match_indices('/')
        .skip(1)
        .map(|(i, _)| &pointer[..i])
        .chain((!pointer.is_empty()).then_some(pointer))
        .any(|p| root.pointer(p).is_some_and(has_id))
}

/// 読み込んだ文書の `$ref` を検査する。同じ文書の同じ参照は 1 回だけ、循環は 1 つにつき 1 回だけ報告する
pub(crate) fn check(docs: &DocSet, main_key: &str) -> Vec<Issue> {
    let mut reported: HashSet<(&str, &str)> = HashSet::new();
    let mut settled = HashSet::new();
    let mut issues = Vec::new();
    for site in docs.sites.iter().filter(|s| !s.rebased) {
        let message = match locate(docs, &site.doc, &site.target) {
            Located::Unresolved => format!("$ref {} の指す先がありません", site.target),
            // パスの正規化の失敗（基準のディレクトリの外など）。ファイルの読み込みの失敗は
            // check の本体が報告する
            Located::BadPath(reason) => format!("$ref の解決に失敗しました: {reason}"),
            Located::Found { doc, pointer, .. } => {
                if !is_endless(docs, (doc, pointer), &mut settled) {
                    continue;
                }
                format!("$ref {} は循環していて、定義に行き着きません", site.target)
            }
            Located::Unsupported | Located::FailedFile(_) => continue,
        };
        if reported.insert((&site.doc, &site.target)) {
            let doc = if site.doc == main_key { "" } else { &site.doc };
            issues.push(Issue {
                message: format!("{message}（場所: {doc}#{}）", site.pointer),
                fatal: true,
            });
        }
    }
    issues
}

/// `start` から `$ref` だけをたどって、まだ報告していない循環に入るか。たどった所は `settled` に残し、
/// 次からはそこで止める（1 つの参照を 1 回しかたどらないので、長い一本道でも参照の数に比例する）
fn is_endless(
    docs: &DocSet,
    start: (String, String),
    settled: &mut HashSet<(String, String)>,
) -> bool {
    let mut trail: HashSet<(String, String)> = HashSet::new();
    let mut at = start;
    let endless = loop {
        if settled.contains(&at) {
            break false;
        }
        let Some(root) = docs.docs.get(&at.0) else {
            break false;
        };
        let next = match root.pointer(&at.1).and_then(ref_str) {
            // 途中の `$id` の中の参照は基準が変わるので、行き先を決められない
            Some(r) if !is_rebased(root, &at.1) => match locate(docs, &at.0, r) {
                Located::Found { doc, pointer, .. } => (doc, pointer),
                // 途中で切れているのは、その参照の場所で報告する
                _ => break false,
            },
            _ => break false,
        };
        trail.insert(std::mem::replace(&mut at, next));
        if trail.contains(&at) {
            break true;
        }
    };
    settled.insert(at);
    settled.extend(trail);
    endless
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

    // --- 以下は PR #158 のレビュー指摘 ---

    /// 戻す前の文字列と同じ名前の定義があっても、戻した名前の定義を指す
    #[test]
    fn パーセントエンコードは先に戻す() {
        let source = "$defs:\n  \"a b\": {title: 空白, type: string}\n  \"a%20b\": {title: 記号, type: integer}\n\
                      properties:\n  user: {$ref: \"#/$defs/a%20b\"}\n";
        assert!(schema(source).is_empty());
        let html = crate::render(SpecKind::JsonSchema, source, None, &NoFiles).html;
        assert!(
            html.contains("string") && !html.contains("integer"),
            "{html}"
        );
        assert_eq!(schema("$ref: \"#%2F$defs%2FNope\"\n").len(), 1);
        // ファイルのパスも戻す
        let files = MapFiles(HashMap::from([("my file.yaml", "A: {type: string}\n")]));
        let source = "properties: {a: {$ref: \"my%20file.yaml#/A\"}}\n";
        assert!(messages(SpecKind::JsonSchema, source, &files).is_empty());
    }

    /// 途中の `$id` の中の参照は基準が変わるので、文書の先頭から数えて循環と決めない
    #[test]
    fn 途中の_id_の中の参照を循環としない() {
        let source = concat!(
            "properties: {user: {$ref: \"#/$defs/A\"}}\n$defs:\n  A:\n",
            "    $id: https://example.org/subschema\n    $ref: \"#/$defs/A\"\n",
            "    $defs: {A: {type: string}}\n",
        );
        assert!(schema(source).is_empty());
        // 途中の `$id` の内側を直に指しても同じ
        let inner = source.replace("\"#/$defs/A\"}}", "\"#/$defs/A/$defs/B\"}}")
            + "      B: {$ref: \"#/$defs/None\"}\n";
        let inner = inner.replace(
            "$defs: {A: {type: string}}\n",
            "$defs:\n      A: {type: string}\n",
        );
        assert!(schema(&inner).is_empty(), "{inner}");
    }

    /// データの中の `$ref` のファイルは読まない（読めなくても、読めた中身が壊れていても報告しない）
    #[test]
    fn データの中の参照のファイルを読まない() {
        struct Panics;
        impl SpecFiles for Panics {
            fn read(&self, rel: &str) -> Result<String, String> {
                panic!("{rel} を読んだ")
            }
        }
        for source in [
            "default: {$ref: \"data.json#/name\"}\n",
            "properties: {a: {example: {$ref: \"data.json\"}}}\n",
            "note: {$ref: \"data.json\"}\n",
        ] {
            assert!(messages(SpecKind::JsonSchema, source, &Panics).is_empty());
            crate::render(SpecKind::JsonSchema, source, None, &Panics);
        }
    }

    /// 別ファイルは、参照で届いた所だけを見る。届いた所は、キーの名前に依らず見る
    #[test]
    fn 別ファイルは届いた所だけを見る() {
        let files = MapFiles(HashMap::from([(
            "common.yaml",
            "default: {properties: {a: {$ref: \"#/x-shared/A\"}}}\nx-shared: {A: {$ref: \"#/Gone\"}}\nOther: {$ref: \"#/Unused\"}\n",
        )]));
        let got = messages(
            SpecKind::JsonSchema,
            "$ref: \"common.yaml#/default\"\n",
            &files,
        );
        assert_eq!(
            got,
            ["$ref #/Gone の指す先がありません（場所: common.yaml#/x-shared/A）"]
        );
    }

    /// Swagger 2.0 のレスポンスの `examples` は例のデータ。3.x の Media Type の `examples` は Example の表
    #[test]
    fn swagger_2_の_examples_はデータ() {
        let v2 = concat!(
            "swagger: \"2.0\"\ninfo: {title: t, version: \"1\"}\npaths:\n  /u:\n    get:\n      responses:\n",
            "        \"200\":\n          description: ok\n          schema: {$ref: \"#/definitions/U\"}\n",
            "          examples: {application/json: {$ref: \"#/data\"}}\n",
        );
        let got = messages(SpecKind::OpenApi, v2, &NoFiles);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("#/definitions/U"), "{got:?}");
        let v3 = "components: {responses: {R: {content: {application/json: {examples: {e: {$ref: \"#/nope\"}}}}}}}\n";
        assert_eq!(openapi(v3).len(), 1);
    }

    /// 長い一本道の参照でも、参照の数に比例する時間で終わる（以前は 1,200 個で約 3.5 秒）
    #[test]
    fn 長い一本道の参照をたどれる() {
        let n = 20_000;
        let mut source = String::from("$defs:\n");
        for i in 0..n {
            source.push_str(&format!("  D{i}: {{$ref: \"#/$defs/D{}\"}}\n", i + 1));
        }
        let end = source.clone() + &format!("  D{n}: {{type: string}}\n");
        assert!(schema(&end).is_empty());
        let looped = source + &format!("  D{n}: {{$ref: \"#/$defs/D0\"}}\n");
        assert_eq!(schema(&looped).len(), 1);
    }

    /// 途中に `$id` のあるスキーマの中の別ファイルは、描画のために読む（検査では、読めなくても報告しない）
    #[test]
    fn 途中の_id_の中の別ファイルも描画する() {
        let files = MapFiles(HashMap::from([
            (
                "common.json",
                "{\"type\": \"object\", \"properties\": {\"user_name\": {\"$ref\": \"deep.json\"}}}",
            ),
            (
                "deep.json",
                "{\"type\": \"string\", \"description\": \"奥の説明\"}",
            ),
        ]));
        let source = "type: object\nproperties:\n  user: {$id: part.json, $ref: common.json}\n";
        assert!(messages(SpecKind::JsonSchema, source, &files).is_empty());
        let html = crate::render(SpecKind::JsonSchema, source, None, &files).html;
        assert!(
            html.contains("user_name") && html.contains("奥の説明"),
            "{html}"
        );
        assert!(!html.contains("読み込み失敗"), "{html}");

        // 基準を決められないので、読めなくても検査では報告しない
        assert!(messages(SpecKind::JsonSchema, source, &NoFiles).is_empty());
        // ほかの場所からも参照していれば報告する（`$id` の中が先でも後でも）
        for source in [
            format!("{source}  other: {{$ref: common.json}}\n"),
            "properties:\n  other: {$ref: common.json}\n  user: {$id: part.json, $ref: common.json}\n".to_string(),
        ] {
            assert_eq!(messages(SpecKind::JsonSchema, &source, &NoFiles).len(), 1, "{source}");
        }
        let broken = MapFiles(HashMap::from([("common.json", "{\"$ref\": \"#/None\"}")]));
        assert!(messages(SpecKind::JsonSchema, source, &broken).is_empty());
        let both = format!("{source}  other: {{$ref: common.json}}\n");
        assert_eq!(messages(SpecKind::JsonSchema, &both, &broken).len(), 1);
    }

    /// OpenAPI 3.2 で増えた場所
    #[test]
    fn openapi_3_2_の場所も見る() {
        let header = "headers: {X: {$ref: \"#/components/headers/None\"}}";
        for media in [
            format!("encoding: {{a: {{{header}}}}}"),
            format!("itemEncoding: {{{header}}}"),
            format!("prefixEncoding: [{{{header}}}]"),
            format!("encoding: {{a: {{encoding: {{b: {{{header}}}}}}}}}"),
            format!("itemEncoding: {{itemEncoding: {{{header}}}}}"),
            format!("itemEncoding: {{prefixEncoding: [{{{header}}}]}}"),
            "schema: {$ref: \"#/components/schemas/None\"}".to_string(),
            "itemSchema: {$ref: \"#/components/schemas/None\"}".to_string(),
        ] {
            for body in [
                format!("components: {{mediaTypes: {{M: {{{media}}}}}}}\n"),
                format!(
                    "components: {{responses: {{R: {{content: {{multipart/mixed: {{{media}}}}}}}}}}}\n"
                ),
            ] {
                assert_eq!(openapi(&body).len(), 1, "{body}");
            }
        }
        assert_eq!(
            openapi("components: {responses: {R: {content: {a/b: {$ref: \"#/components/mediaTypes/None\"}}}}}\n").len(),
            1
        );
    }
}
