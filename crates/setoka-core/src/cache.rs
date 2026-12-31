//! インクリメンタルビルドのページ単位キャッシュ（`.setoka/cache/`）。
//!
//! 方針: **高価なページ派生物（メタ・本文 HTML・検索 tf・llms 正規化 md）だけ**を
//! キャッシュし、安価なテンプレート合成・集約（nav/pager/fst/llms 連結）は毎回
//! 全実行する。クロスページ依存はテンプレート段に閉じているため、この分離で
//! 依存解析なしに正しさを保てる。
//!
//! キーは 2 段構成:
//! - **envKey**: 設定・setoka バージョン・トークナイザモデル等の全入力。
//!   不一致なら全キャッシュを破棄してフルビルドへ縮退する
//! - **routesKey**: 非 draft ページの rel→route 集合。`.md` リンク解決の入力なので、
//!   ページの追加・削除・改名時は本文 HTML キャッシュだけを安全側で全破棄する
//!   （メタ・検索 tf・llms はページ単体の派生物なので温存できる）
//!
//! 不整合・破損は常に「キャッシュなし = フルビルド」へ縮退する。
//! `.setoka/cache/` の削除はいつでも安全。

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::model::{Frontmatter, TocEntry};
use crate::urlpath::rel_to_slash;

/// キャッシュフォーマットのバージョン。ビルドロジックが変わって
/// キャッシュ内容の意味が変わるときに上げる（安全弁）
/// - v2: openapi/jsonschema ブロックの SSR 追加（本文 HTML の生成ロジック変更）
/// - v3: flowchart スタイル構文の SSR ＋ OpenAPI ファイル間 $ref（同上）
/// - v4: content 同伴アセットの相対参照を絶対 URL へ書き換え（同上）
/// - v5: state / ER / class 図のスタイル構文 SSR（従来フォールバックが SSR 成功へ）
/// - v6: OpenAPI の schemas 一覧＋Swagger 2.0 対応（components を持つ既存ページの
///   本文 HTML も変わる）
/// - v7: mindmap / timeline の SSR 追加（従来フォールバックが SSR 成功へ）
/// - v8: 検索 tf に出現位置を追加（インデックスフォーマット v3・フレーズ検索の土台）
/// - v9: コードブロックの行 span 化＋表示メタ（title / 行ハイライト / 行番号）
/// - v10: frontmatter に aliases を追加（CachedMeta の Frontmatter に載る）
/// - v11: コンテンツインクルード（`file=`）— 本文 HTML と検索 tf の両方が変わる
/// - v12: 図表番号と相互参照（CachedMeta に labels 追加・キャプション行の HTML 化）
/// - v13: 折りたたみ（`> [!NOTE]-` → `<details>` の AST 組み替え）。Phase 44 で
///   本文 HTML の生成ロジックを変えたのに bump し忘れていた分を後追いで計上する
/// - v14: 検索 tf のキャッシュキーへ「インクルード参照先の内容ハッシュ」を追加
///   （参照先だけの編集で検索結果が更新されなかった不具合の修正）
/// - v15: `markdown.highlight.enabled: false` でも `file=` インクルードと表示メタ
///   （title / 行ハイライト / 行番号）を反映する。従来は着色より前で早期 return して
///   おり本文が空になっていた。加えて外部依存フラグが立たず、`file=` ページが誤って
///   本文キャッシュに載っていたため、既存エントリを捨てる必要がある
/// - v16: タブ / コードグループ（` ```rust tab="Rust" `）。隣接フェンスが
///   radio + label + panel のマークアップで包まれるので本文 HTML が変わる
/// - v17: Markdown 断片のインクルード（` ```include `）。従来は `file=` の
///   コード引用として描画されていた意味が展開へ変わり、検索 tf の deps 判定も
///   断片を含むようになる
/// - v18: 用語集・略語（`markdown.glossary`）。本文中の初出が
///   `<abbr title="…">` で包まれるので本文 HTML が変わる
/// - v19: comrak の `cjk_friendly_emphasis`（日本語の約物に隣接した強調）と
///   `description_lists`（`: ` の定義リスト）を有効化。どちらもパースが変わる
/// - v20: frontmatter に `lintDisable`（ページ単位の lint 抑制）を追加
///   （CachedMeta の Frontmatter に載る）
/// - v21: packet の SSR 追加（従来フォールバックが SSR 成功へ）
/// - v22: route → URL のパーセントエンコード（本文リンクの `.md` 解決結果が
///   `encode_path` を通り、著者がエンコード済みで書いた参照もデコードして解決する）
/// - v23: 見出しのパーマリンク（id を見出し自身へ・リンクを末尾に aria-label 付きで。
///   本文 HTML が変わる）と、CachedBody に本文の分量（読了時間・文字数）・
///   CachedMeta の Frontmatter に `readingTime` を追加（Phase 78。bump を 1 回に束ねた）
/// - v24: CachedMeta の Frontmatter に `pageMd`（ページ単位 Markdown を配信しない）を追加
///   （Phase 83。旧キャッシュは `pageMd` を読まずに作られているので捨てる）
/// - v25: frontmatter の YAML パーサを serde_yaml_ng から saphyr へ置き換え（Phase 88）。
///   最後のキーのブロックスカラーに末尾の改行が付くなど、CachedMeta の Frontmatter の値が変わりうる
/// - v26: comrak 0.55 → 0.56（autolink の解釈を cmark-gfm に合わせた変更と、位置情報の修正。
///   docs と雛形の出力は変わらなかったが、本文 HTML と CachedMeta の位置が変わりうる）
/// - v27: CachedSection に節のタイトルの token（`title_terms`。検索時のタイトル一致の倍率）、
///   CachedMeta の Frontmatter に `search`（検索から外す）を追加（Phase 89。bump を 1 回に束ねた）
/// - v28: 外部 URL の判定を先頭のスキームだけで行う（Phase 90。PR #66 のレビュー指摘）。
///   `/search/?q=https://…` のようにクエリに URL を含むリンクにも base が付き、本文 HTML が変わる
/// - v29: content の外を指す相対リンク（`..` がルートより上へ出る）を書いたまま残す（Phase 91）。
///   以前は出た分の `..` を捨てて中のページ・ファイルの URL にしていた
/// - v30: comrak 0.56 → 0.59（0.58 にテーブルのセルの描画が二次時間になる不具合の修正。ほかは
///   既定で無効の拡張の追加。docs と雛形の出力は変わらなかったが、本文 HTML が変わりうる）
/// - v31: unicode-normalization 0.1.25 → 0.1.26（正規化のデータが Unicode 17.0.0 → 18.0.0）。
///   分かち書きは語を NFKC で正規化して検索 tf に入れるので、Unicode 18 で割り当てられた文字を
///   含むページの tf が、作り直した検索 wasm の正規化と合わなくなる（既存の文字は変わらない）
/// - v32: saphyr・saphyr-parser 0.2.2 → 0.3.3。入力の最後の空のブロックスカラー（`description: |`）が
///   `"\n"` ではなく `""` になり、CachedMeta の Frontmatter の値が変わる（改行だけの description を
///   出さなくなる。docs と雛形の出力は変わらなかった）
/// - v33: tankan の state 図の事前スキャンと本処理を同じ規則にした（Phase 92 の fuzz）。`state<タブ>A {`
///   のように panic してクライアント描画に切り替わっていた図が SSR で描けるようになり、本文 HTML が変わる
/// - v34: 名前を setoka へ変えた（v0.21 Phase 94）。生成の規則は同じで、指紋が変わったのは試験用の
///   プロジェクトの原稿のコードブロックの文言が変わったため。キャッシュの置き場も `.setoka/` に変わる
/// - v35: saphyr・saphyr-parser 0.3.4 → 0.4.1（v0.23 Phase 113）。今まで構文エラーだった YAML（`:` の後の
///   タブなど）が読めるようになり、そうした API 仕様のブロックの本文 HTML がエラーボックスから描画に変わる。
///   本文のキャッシュは原稿のハッシュで照合するので、版を上げないと古いエラーボックスが残る（PR #131 の
///   レビュー指摘。試験用のプロジェクトの指紋は変わらない）
/// - v36: comrak 0.59 → 1.2.0（v0.23 Phase 111）。1.x の仕様の変化（記号だけの見出しの id・同じ脚注の
///   定義の重複・`>[!NOTE]`・表の `\\|`・`_www.…_` の自動リンク・複数行のインライン数式の改行を空白に
///   変えない）と、llms の正規形（整形）の変化（数式が有効なときの `$` のエスケープ・説明の直前に空行の
///   無い定義リスト）
/// - v37: v0.23.0 の前の `cargo update` で、Unicode のデータを持つ依存が Unicode 18 に上がった。comrak の Anchorizer が
///   見出しの id に残す文字を決める finl_unicode 1.4.0 → 1.5.1 で、Unicode 18 で割り当てられた文字（U+1B123 など）が
///   id に残るようになり、続く同じ名前の見出しの番号もずれる。ほかに unicode-segmentation 1.14.0（分かち書きの前処理）と
///   regex-syntax 0.8.12（ハイライト）も上がった。試験用のプロジェクトに U+1B123 の見出しを足した（PR #148 のレビュー指摘）
/// - v38: 外部ファイルを読むページ（コード引用・Markdown 断片・仕様ファイル）の本文 HTML もキャッシュし、読んだ
///   ファイルの SHA-256 を `bodyDeps` に持つ（v0.24 Phase 116）。本文の生成の規則は変わらない
/// - v39: API 仕様の `$ref` のポインタがパーセントエンコードしてあっても解決する（`#/…/%E4%BD%8F%E6%89%80` など。v0.24
///   Phase 118）。今まで「未解決の参照」の注記だったブロックの本文 HTML が変わる
pub const CACHE_FORMAT_VERSION: u32 = 39;

/// キャッシュする派生物の指紋（`CACHE_FORMAT_VERSION` を最後に上げたときの値。10-12 レビューの R9）。
///
/// setoka-cli のテスト（`commands::build::tests::キャッシュの中身が変わったら版を上げる`）が、記法を
/// 一通り使う試験用のプロジェクトを実際にビルドし、保存されたキャッシュの中身（meta・body・search・
/// llms）の SHA-256 をこの値と照合する。生成のロジック・依存の更新・キャッシュする型の変更で中身が
/// 変わると失敗するので、`CACHE_FORMAT_VERSION` を上げて、テストが出す (新しい版, 指紋) にここを
/// 書き直す（以前は版を上げるのがコメントと手順だけで、v13 は上げ忘れて後から計上した）。
/// 試験用のプロジェクトの原稿を書き換えたときも指紋が変わり版を上げることになるが、利用者側で
/// フルビルドが 1 回走るだけ
#[doc(hidden)]
pub const CACHE_FINGERPRINT: (u32, &str) = (
    39,
    "1efe94c97747633a11ddc1cdcfc5fc8b11ef68c56f3333112d89491205d92f59",
);

/// パス1（extract_meta）の結果
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedMeta {
    pub frontmatter: Frontmatter,
    /// frontmatter → h1 → ファイル名で解決済みのタイトル
    pub title: String,
    pub toc: Vec<TocEntry>,
    /// 図表キャプションのラベル（相互参照のターゲット）
    pub labels: Vec<crate::model::CrossrefLabel>,
}

/// パス2（render_body_html）の結果
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedBody {
    /// syntect クラス・SSR SVG 込みの本文 HTML
    pub html: String,
    /// mermaid SSR がフォールバックしたか（mermaid.js 読込要否の判定に使う）
    pub mermaid_fallback: bool,
    /// 本文の分量（読了時間・文字数）。Markdown 断片を展開した後で数えた値。
    /// 断片が変われば本文ごと作り直す（`PageCacheEntry::body_deps`）ので、参照先の編集でも古くならない
    pub reading: crate::model::ReadingStats,
}

/// パス4（検索）の 1 セクション。tf はタイトル・見出し重み適用済み
/// （全ヒット時はトークナイザの構築自体をスキップできる）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedSection {
    pub anchor: Option<String>,
    pub heading: Option<String>,
    /// fragment 用に空白折り畳み済みのセクション全文
    pub text: String,
    /// 重み付き文書長
    pub doc_len: u32,
    /// token → (重み付き出現数, 出現位置列)。位置はフィールド連結ストリーム
    /// （body → heading → title、境界にギャップ）上のトークン添字・昇順・絶対値
    /// （delta 化はシャードエンコード時に行う）
    pub tf: Vec<(String, u32, Vec<u32>)>,
    /// 節のタイトルの token（先頭の節はページタイトル、ほかの節は見出し）。
    /// 検索時のタイトル一致の倍率に使う（mikan の `SectionInput::title_terms`）
    pub title_terms: Vec<String>,
}

/// 1 ページぶんのキャッシュエントリ（`pages/<sha256(rel)>.json`）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageCacheEntry {
    /// content 相対パス（デバッグ用に平文で保持）
    pub rel: String,
    /// ページキー: sha256(source)
    pub source_sha256: SourceHash,
    pub meta: Option<CachedMeta>,
    pub body: Option<CachedBody>,
    /// 本文 HTML を作るときに読んだ外部ファイル（コード引用・Markdown 断片・仕様ファイルと、その中の
    /// ファイル `$ref`）のパスと SHA-256（v0.24 Phase 116）。1 つでも変わったか読めなければ本文を使わない。
    /// 下の `search_deps_sha256` と同じ理由で `source_sha256` へ畳み込まない
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub body_deps: BTreeMap<String, SourceHash>,
    pub search: Option<Vec<CachedSection>>,
    /// 検索 tf が依存する外部ファイル（`file=` の参照先）の内容ハッシュ。
    /// コード引用は `search.index_code` 有効時のみ、Markdown 断片（```include）は
    /// 常に対象。どちらも無ければ None。
    ///
    /// ⚠️ **`source_sha256` へ畳み込んではいけない**。[`BuildCache::store`] は
    /// source_sha256 の不一致でエントリを丸ごと作り直すため、参照先が変わるたびに
    /// meta / body / llms まで巻き添えでリセットされる（＝毎ビルド全ミス）
    #[serde(default)]
    pub search_deps_sha256: Option<String>,
    /// llms-full 用の正規化 Markdown
    pub llms: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GlobalMeta {
    format_version: u32,
    env_key: String,
    routes_key: String,
}

/// キャッシュヒット数の統計（ビルドログ用）
#[derive(Debug, Default, Clone, Copy)]
pub struct CacheStats {
    pub meta_hits: usize,
    pub body_hits: usize,
    pub body_misses: usize,
    pub search_hits: usize,
    /// search_hits と対でビルドログへ出す。キャッシュ無効化の回帰が数値で見える
    pub search_misses: usize,
    pub llms_hits: usize,
}

struct PageState {
    entry: PageCacheEntry,
    dirty: bool,
}

struct Inner {
    pages: HashMap<String, PageState>,
    /// このビルドで参照・更新された rel（save 時にこれ以外を purge）
    touched: HashSet<String>,
    routes_key: String,
    stats: CacheStats,
}

/// ビルド全体で共有するページキャッシュ。`&self` API（内部 Mutex）
pub struct BuildCache {
    dir: PathBuf,
    env_key: String,
    inner: Mutex<Inner>,
}

impl BuildCache {
    /// `.setoka/cache/` を読み込む。formatVersion / envKey 不一致・破損は
    /// 空キャッシュ（= フルビルド）として開始する
    pub fn load(dir: &Path, env_key: &str) -> Self {
        let mut pages = HashMap::new();
        let mut routes_key = String::new();

        let global: Option<GlobalMeta> = fs::read(dir.join("global.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok());
        let valid = global
            .as_ref()
            .is_some_and(|g| g.format_version == CACHE_FORMAT_VERSION && g.env_key == env_key);

        if valid {
            routes_key = global.expect("valid 判定済み").routes_key;
            if let Ok(entries) = fs::read_dir(dir.join("pages")) {
                for entry in entries.flatten() {
                    let Ok(bytes) = fs::read(entry.path()) else {
                        continue;
                    };
                    let Ok(page): Result<PageCacheEntry, _> = serde_json::from_slice(&bytes) else {
                        continue; // 破損エントリは無視（そのページだけフルビルド）
                    };
                    pages.insert(
                        page.rel.clone(),
                        PageState {
                            entry: page,
                            dirty: false,
                        },
                    );
                }
            }
        }

        Self {
            dir: dir.to_path_buf(),
            env_key: env_key.to_string(),
            inner: Mutex::new(Inner {
                pages,
                touched: HashSet::new(),
                routes_key,
                stats: CacheStats::default(),
            }),
        }
    }

    /// ビルド開始時に呼ぶ（watch セッションでの再利用のため stats/touched をリセット）
    pub fn begin_build(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.touched.clear();
        inner.stats = CacheStats::default();
    }

    /// サイトモデル確定後に呼ぶ。routes（rel→route 集合）が前回と違えば
    /// 本文 HTML キャッシュだけを全破棄する（メタ・検索・llms は温存）
    pub fn set_routes_key(&self, key: String) {
        let mut inner = self.inner.lock().unwrap();
        if inner.routes_key != key {
            for state in inner.pages.values_mut() {
                if state.entry.body.take().is_some() {
                    state.dirty = true;
                }
            }
            inner.routes_key = key;
        }
    }

    /// 複数パートを連結した sha256 hex（envKey / routesKey 計算用）
    pub fn sha256_hex_parts(parts: &[&[u8]]) -> String {
        let mut hasher = Sha256::new();
        for part in parts {
            hasher.update(part);
            hasher.update([0u8]); // パート境界（連結の曖昧さ防止）
        }
        hex(&hasher.finalize())
    }

    pub fn meta(&self, rel: &Path, hash: &SourceHash) -> Option<CachedMeta> {
        let rel = rel_to_slash(rel);
        let mut inner = self.inner.lock().unwrap();
        inner.touched.insert(rel.clone());
        let hit = inner
            .pages
            .get(&rel)
            .filter(|s| s.entry.source_sha256 == *hash)
            .and_then(|s| s.entry.meta.clone());
        if hit.is_some() {
            inner.stats.meta_hits += 1;
        }
        hit
    }

    pub fn store_meta(&self, rel: &Path, hash: &SourceHash, meta: CachedMeta) {
        self.store(&rel_to_slash(rel), hash, |entry| entry.meta = Some(meta));
    }

    /// 本文 HTML のキャッシュ。描画のときに外部ファイルを読んだページは、`project_root` からそのファイルを
    /// 読み直し、すべて同じ中身のときだけ返す
    pub fn body(
        &self,
        rel: &Path,
        hash: &SourceHash,
        project_root: Option<&Path>,
    ) -> Option<CachedBody> {
        let rel = rel_to_slash(rel);
        let found = {
            let mut inner = self.inner.lock().unwrap();
            inner.touched.insert(rel.clone());
            inner
                .pages
                .get(&rel)
                .filter(|s| s.entry.source_sha256 == *hash)
                .and_then(|s| Some((s.entry.body.clone()?, s.entry.body_deps.clone())))
        };
        // ファイルの読み込みはロックの外で行う（ほかのページの描画を待たせない）
        let hit = found.and_then(|(body, deps)| {
            let fresh = deps.is_empty()
                || project_root.is_some_and(|root| crate::include::files_unchanged(root, &deps));
            fresh.then_some(body)
        });
        let mut inner = self.inner.lock().unwrap();
        if hit.is_some() {
            inner.stats.body_hits += 1;
        } else {
            inner.stats.body_misses += 1;
        }
        hit
    }

    /// `deps` は描画のときに読んだ外部ファイル（[`crate::FileDeps::into_cache_key`]）
    pub fn store_body(
        &self,
        rel: &Path,
        hash: &SourceHash,
        deps: BTreeMap<String, SourceHash>,
        body: CachedBody,
    ) {
        self.store(&rel_to_slash(rel), hash, |entry| {
            entry.body = Some(body);
            entry.body_deps = deps;
        });
    }

    /// 検索 tf のキャッシュ。`deps_hash` はインクルード参照先の内容ハッシュ
    /// （引用なしは None）。source が同じでも参照先が変われば miss になる
    pub fn search(
        &self,
        rel: &Path,
        hash: &SourceHash,
        deps_hash: Option<&str>,
    ) -> Option<Vec<CachedSection>> {
        let rel = rel_to_slash(rel);
        let mut inner = self.inner.lock().unwrap();
        inner.touched.insert(rel.clone());
        let hit = inner
            .pages
            .get(&rel)
            .filter(|s| {
                s.entry.source_sha256 == *hash && s.entry.search_deps_sha256.as_deref() == deps_hash
            })
            .and_then(|s| s.entry.search.clone());
        match hit.is_some() {
            true => inner.stats.search_hits += 1,
            false => inner.stats.search_misses += 1,
        }
        hit
    }

    pub fn store_search(
        &self,
        rel: &Path,
        hash: &SourceHash,
        deps_hash: Option<&str>,
        sections: Vec<CachedSection>,
    ) {
        let deps = deps_hash.map(str::to_string);
        self.store(&rel_to_slash(rel), hash, |entry| {
            entry.search = Some(sections);
            entry.search_deps_sha256 = deps;
        });
    }

    pub fn llms(&self, rel: &Path, hash: &SourceHash) -> Option<String> {
        let rel = rel_to_slash(rel);
        let mut inner = self.inner.lock().unwrap();
        inner.touched.insert(rel.clone());
        let hit = inner
            .pages
            .get(&rel)
            .filter(|s| s.entry.source_sha256 == *hash)
            .and_then(|s| s.entry.llms.clone());
        if hit.is_some() {
            inner.stats.llms_hits += 1;
        }
        hit
    }

    pub fn store_llms(&self, rel: &Path, hash: &SourceHash, normalized: String) {
        self.store(&rel_to_slash(rel), hash, |entry| {
            entry.llms = Some(normalized)
        });
    }

    /// 原稿のハッシュが変わっていたら他の派生物を巻き添えにせず**エントリごと作り直す**
    /// （古い source の派生物を混在させない）
    fn store(&self, rel: &str, hash: &SourceHash, update: impl FnOnce(&mut PageCacheEntry)) {
        let mut inner = self.inner.lock().unwrap();
        inner.touched.insert(rel.to_string());
        let state = inner
            .pages
            .entry(rel.to_string())
            .or_insert_with(|| PageState {
                entry: PageCacheEntry {
                    rel: rel.to_string(),
                    source_sha256: hash.clone(),
                    meta: None,
                    body: None,
                    body_deps: BTreeMap::new(),
                    search: None,
                    search_deps_sha256: None,
                    llms: None,
                },
                dirty: true,
            });
        if state.entry.source_sha256 != *hash {
            state.entry = PageCacheEntry {
                rel: rel.to_string(),
                source_sha256: hash.clone(),
                meta: None,
                body: None,
                body_deps: BTreeMap::new(),
                search: None,
                search_deps_sha256: None,
                llms: None,
            };
        }
        update(&mut state.entry);
        state.dirty = true;
    }

    pub fn stats(&self) -> CacheStats {
        self.inner.lock().unwrap().stats
    }

    /// ビルド**成功時のみ**呼ぶ。dirty エントリを書き出し、
    /// このビルドで touched に現れなかったエントリ（削除ページ）を purge する
    pub fn save(&self) -> std::io::Result<()> {
        let mut inner = self.inner.lock().unwrap();
        let pages_dir = self.dir.join("pages");
        // `.setoka/cache/pages` がシンボリックリンクだと、以下の書き出しと
        // stale 掃除（remove_file）がリンク先へ届く。dist と同じ規律で守る（作成・削除とも経路を検査する口を通す）
        crate::output::create_dir_all_under(&self.dir, &pages_dir)?;

        // 削除ページのエントリを落とす
        let stale: Vec<String> = inner
            .pages
            .keys()
            .filter(|rel| !inner.touched.contains(*rel))
            .cloned()
            .collect();
        for rel in stale {
            inner.pages.remove(&rel);
        }

        // dirty のみ書き出し
        let mut expected: HashSet<String> = HashSet::new();
        for state in inner.pages.values_mut() {
            let file = format!("{}.json", sha256_hex(state.entry.rel.as_bytes()));
            expected.insert(file.clone());
            if state.dirty {
                crate::output::write_under(&pages_dir, &file, &serde_json::to_vec(&state.entry)?)?;
                state.dirty = false;
            }
        }

        // pages/ 内の未知・stale ファイルを掃除
        if let Ok(entries) = fs::read_dir(&pages_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if !expected.contains(&name) {
                    let _ = crate::output::remove_file_under(&pages_dir, &entry.path());
                }
            }
        }

        let global = GlobalMeta {
            format_version: CACHE_FORMAT_VERSION,
            env_key: self.env_key.clone(),
            routes_key: inner.routes_key.clone(),
        };
        // ⚠️ global.json は事実上のコミットレコード（load はこれの format_version と
        // env_key が一致したときだけ pages/ を読む）。**ここだけ原子的に書く** ——
        // 書き込み途中で中断されると次回の load が壊れた JSON を掴んでキャッシュを
        // 全部捨てることになる（実害はフルビルドへの縮退だけだが、tmp + rename で安価に防げる）
        crate::output::write_atomic_under(
            &self.dir,
            "global.json",
            &serde_json::to_vec_pretty(&global)?,
        )?;
        Ok(())
    }
}

/// 原稿（と描画のときに読んだ外部ファイル）の SHA-256（hex）。キャッシュのエントリが今の中身から
/// 作ったものかの照合に使う。原稿の分はページを読み込むときに 1 回だけ計算し、[`crate::Page::source_hash`] に持つ。
/// ページのパス（キャッシュのキー）と取り違えないよう型を分けている（10-12 レビューの R10。
/// v0.23 Phase 110 までは `meta(&str, &str)` で、2 つの文字列を入れ替えてもコンパイルが通った）
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SourceHash(String);

impl SourceHash {
    /// 原稿の本文から作る
    pub fn of(source: &str) -> Self {
        Self(sha256_hex(source.as_bytes()))
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn src(source: &str) -> SourceHash {
        SourceHash::of(source)
    }

    fn body(html: &str) -> CachedBody {
        CachedBody {
            html: html.to_string(),
            mermaid_fallback: false,
            reading: Default::default(),
        }
    }

    #[test]
    fn 保存と再読込のラウンドトリップ() {
        let dir = tempfile::tempdir().unwrap();
        let cache = BuildCache::load(dir.path(), "env1");
        cache.set_routes_key("r1".to_string());
        cache.store_body(
            Path::new("guide/a.md"),
            &src("src"),
            BTreeMap::new(),
            body("<p>a</p>"),
        );
        cache.save().unwrap();

        let cache2 = BuildCache::load(dir.path(), "env1");
        cache2.set_routes_key("r1".to_string());
        let hit = cache2.body(Path::new("guide/a.md"), &src("src"), None);
        assert_eq!(hit.unwrap().html, "<p>a</p>");
    }

    #[test]
    fn env_key_不一致は空キャッシュとして開始() {
        let dir = tempfile::tempdir().unwrap();
        let cache = BuildCache::load(dir.path(), "env1");
        cache.store_body(Path::new("a.md"), &src("src"), BTreeMap::new(), body("x"));
        cache.save().unwrap();

        let cache2 = BuildCache::load(dir.path(), "env2");
        assert!(cache2.body(Path::new("a.md"), &src("src"), None).is_none());
    }

    #[test]
    fn routes_key_不一致は_body_のみ破棄して他は温存() {
        let dir = tempfile::tempdir().unwrap();
        let cache = BuildCache::load(dir.path(), "env1");
        cache.set_routes_key("r1".to_string());
        cache.store_body(Path::new("a.md"), &src("src"), BTreeMap::new(), body("x"));
        cache.store_llms(Path::new("a.md"), &src("src"), "md".to_string());
        cache.save().unwrap();

        let cache2 = BuildCache::load(dir.path(), "env1");
        cache2.set_routes_key("r2".to_string()); // ページ追加/削除相当
        assert!(cache2.body(Path::new("a.md"), &src("src"), None).is_none());
        assert_eq!(
            cache2.llms(Path::new("a.md"), &src("src")).as_deref(),
            Some("md")
        );
    }

    #[test]
    fn source_変更は全派生物を巻き添えにする() {
        let dir = tempfile::tempdir().unwrap();
        let cache = BuildCache::load(dir.path(), "env1");
        cache.store_body(Path::new("a.md"), &src("v1"), BTreeMap::new(), body("x"));
        cache.store_llms(Path::new("a.md"), &src("v1"), "md".to_string());
        // source が変わって body だけ新しく入った → llms は旧 source の値を返さない
        cache.store_body(Path::new("a.md"), &src("v2"), BTreeMap::new(), body("y"));
        assert!(cache.llms(Path::new("a.md"), &src("v2")).is_none());
    }

    #[test]
    fn touched_外のエントリは_save_で_purge_される() {
        let dir = tempfile::tempdir().unwrap();
        let cache = BuildCache::load(dir.path(), "env1");
        cache.store_body(Path::new("a.md"), &src("src"), BTreeMap::new(), body("x"));
        cache.store_body(
            Path::new("deleted.md"),
            &src("src"),
            BTreeMap::new(),
            body("y"),
        );
        cache.save().unwrap();

        let cache2 = BuildCache::load(dir.path(), "env1");
        cache2.begin_build();
        // a.md だけ touch（deleted.md は走査に現れなかった想定）
        let _ = cache2.body(Path::new("a.md"), &src("src"), None);
        cache2.save().unwrap();

        let cache3 = BuildCache::load(dir.path(), "env1");
        assert!(cache3.body(Path::new("a.md"), &src("src"), None).is_some());
        assert!(
            cache3
                .body(Path::new("deleted.md"), &src("src"), None)
                .is_none()
        );
    }

    /// `pages/` に置かれた要らないリンクは、リンク自体を消す。残すと、同じパスの原稿を戻したときに
    /// そのリンクでキャッシュの保存が断られ、build がエラーになる（PR #112 のレビュー指摘）
    #[cfg(unix)]
    #[test]
    fn pages_の要らないリンクは掃除で消え_後で同じ名前に保存できる() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let target = outside.path().join("keep.json");
        fs::write(&target, b"keep").unwrap();
        let cache = BuildCache::load(dir.path(), "env1");
        cache.store_body(Path::new("a.md"), &src("src"), BTreeMap::new(), body("x"));
        cache.save().unwrap();
        let link = dir
            .path()
            .join("pages")
            .join(format!("{}.json", sha256_hex(b"restored.md")));
        std::os::unix::fs::symlink(&target, &link).unwrap();

        let cache2 = BuildCache::load(dir.path(), "env1");
        cache2.begin_build();
        let _ = cache2.body(Path::new("a.md"), &src("src"), None);
        cache2.save().unwrap();
        assert!(link.symlink_metadata().is_err(), "リンクは消える");
        assert_eq!(fs::read(&target).unwrap(), b"keep", "リンク先は残る");

        let cache3 = BuildCache::load(dir.path(), "env1");
        cache3.store_body(
            Path::new("restored.md"),
            &src("src"),
            BTreeMap::new(),
            body("y"),
        );
        cache3.save().unwrap();
    }

    #[test]
    fn 破損した_global_json_は空キャッシュとして開始() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("global.json"), b"{ broken").unwrap();
        let cache = BuildCache::load(dir.path(), "env1");
        assert!(cache.body(Path::new("a.md"), &src("src"), None).is_none());
    }

    #[test]
    fn stats_はヒットとミスを数える() {
        let dir = tempfile::tempdir().unwrap();
        let cache = BuildCache::load(dir.path(), "env1");
        let _ = cache.body(Path::new("a.md"), &src("src"), None); // miss
        cache.store_body(Path::new("a.md"), &src("src"), BTreeMap::new(), body("x"));
        let _ = cache.body(Path::new("a.md"), &src("src"), None); // hit
        let stats = cache.stats();
        assert_eq!(stats.body_misses, 1);
        assert_eq!(stats.body_hits, 1);
    }
}
