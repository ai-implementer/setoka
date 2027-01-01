# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## プロジェクト概要

setoka は Markdown の設計書を静的 HTML ドキュメントサイトに変換する Rust 製ツール
（Cargo workspace、MSRV 1.99 / edition 2024。公開ライブラリの kabosu・tankan も同じ）。

- **日本語で書く** — 対話・コメント・ドキュメント・テスト名すべて
- **コミットはユーザの指示があるまで行わない**（push もユーザが行う運用）

プロジェクトスキル（`.claude/skills/`）:

| 目的 | スキル |
| --- | --- |
| 検証一式（CI 相当 ＋ e2e） | `verify` |
| 実機確認（ブラウザ配信） | `run` |
| リリース | `release` |
| 汎用ライブラリの crates.io 公開 | `publish-crate` |
| Markdown 記法・本文レンダリング機能の追加 | `add-markdown-feature` |
| テーマ JS / アセットの追加 | `add-theme-asset` |
| tankan の図種追加 | `tankan-add-diagram` |
| vendor 資産更新 | `vendor-update` |
| 依存の更新と監視（dependabot の PR・勧告・cargo-deny の失敗） | `dependency-update` |
| 開発コンテナ操作 | `dev-container` |

apple container CLI 自体の汎用リファレンスはユーザスキル `apple-container`。

## コマンド

```bash
cargo build --workspace
cargo test --workspace                        # insta スナップショットテストを含む
cargo test -p setoka-core 正規化                # 単一 crate・テスト名でフィルタ（テスト名は日本語）
cargo test -p setoka-core --test normalize_test # ファイル単位で絞るならこちら
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

CI 相当の検証一式（ci.yml と同じ順序・罠込み）は `verify` スキル。cargo test に含まれない追加の確認:

```bash
rustup target add wasm32-unknown-unknown
cargo check -p mikan-wasm --target wasm32-unknown-unknown
cargo check -p tankan --target wasm32-unknown-unknown

# e2e（CLI 実機確認）— 古いバイナリで確かめないよう必ず先にビルドする
cargo build -p setoka-cli
./target/debug/setoka new /tmp/e2e-docs && cd /tmp/e2e-docs
"$OLDPWD/target/debug/setoka" build && "$OLDPWD/target/debug/setoka" check
```

- **CLI の終了コード規約**: 0 = 成功 / 1 = 違反あり（lint・check・fmt --check）/ 2 = 実行エラー
- **CLI の実行文脈は `cx.rs` の `Cx` に集約する**（サブコマンドをまたいで効く引数の器。
  `--root` の `canonicalize` は `Cx::new` が唯一の受け口 = 「`Cx` を持っている＝
  正規化済み絶対パス」が不変条件）。グローバル引数を足すときは
  `cli.rs` の `GlobalArgs` へ（`global = true` が必須）
  - **グローバル引数同士の排他は `conflicts_with` だけでは足りない** — clap は
    トップレベルとサブコマンドを別々に検証するので `setoka -q build -v` が通る。
    `Cli::parse_validated` のパース後検証に足す（`main` とテストはこれを通す）
- **insta スナップショット**: 差分が出たら内容を必ず目視してから更新する
  - `cargo insta review` は cargo-insta が要る（**ホストに入っていないことがある**。
    開発コンテナには同梱）
  - 無ければ `INSTA_UPDATE=always cargo test -p <crate>` で直接更新して `git diff` で確認
  - CI は `INSTA_UPDATE=no` で未承認を失敗にする
- **vendor 更新スクリプト**:
  - `scripts/build-search-wasm.sh` — wasm-bindgen-cli は workspace の
    `wasm-bindgen = "=x.y.z"` と完全同一バージョン必須
  - `scripts/vendor-mermaid.sh` / `scripts/vendor-katex.sh` / `scripts/vendor-vaporetto-model.sh`
  - `scripts/vendor-toml-test.sh` — kabosu のテスト。**タグはスイートの版で仕様の版ではない**
    = 1.0 の選別は上流の `files-toml-1.0.0`
  - **vendor 資産を更新したら第三者ライセンスの通知も作り直される**（`scripts/third-party-licenses.sh`。
    Phase 81）。dist 用の 2 枚（`_assets/vendor/`・`_search/` の `THIRD-PARTY-LICENSES.txt`）は
    バイナリに埋め込むのでコミットし、アーカイブ用は release.yml の `licenses` ジョブが毎回作る
    （コミットしない）。cargo-about は版を固定（`--features cli` が要る）、mermaid の
    束ねたパッケージの取得に jq が要る。設定と two-face の一覧は `licenses/`（`README.md` 参照）
  - **cargo-about は本文の無い・認識できない crate で SPDX の雛形に戻り、`--fail` でも止まらない**
    （著作権表示が `<year> <copyright holders>` のまま出る）。スクリプトは雛形が残ると失敗するので、
    ファイルがあれば `licenses/about.toml` の clarify、無ければ `licenses/supplements.tsv` で補う。
    npm 側は LICENSE が無ければ README の License 節から取り、無ければ止まる
  - **使ってよいライセンスの一覧は `licenses/about.toml` と `deny.toml`（cargo-deny）の 2 か所**。
    片方だけ足すと生成か CI の片方だけが通る（`third-party-licenses.sh check` が一致を照合）
  - **検索 wasm に入る crate の版が Cargo.lock で変わったら wasm を作り直す**（コミット済みの
    wasm が古い版のまま残り、vaporetto ならトークナイザがずれる）。`third-party-licenses.sh check` が
    `_search/THIRD-PARTY-LICENSES.txt` の crate と版の集合を、mikan-wasm の wasm32 向け依存
    （`cargo tree`）と照合して知らせる（Phase 82）。**Cargo.lock に版があるかだけで照合しない** =
    同じ crate の旧版がネイティブ側に残ると見逃す（PR #32 のレビュー指摘）
  - vendor 資産の勧告は `scripts/vendor-advisories.sh`（deps.yml が週次）。版は
    `crates/setoka-theme/licenses/` の記録から読み、除外は「GHSA の ID とパッケージ@版」の組

## 実装とレビュー対応の進め方

原稿・設定・出力を書き換える機能と、入力の種類が多い解析（Markdown・YAML・図など）を変えるときの手順。
Phase 119（PR #161）で、同じ「自動修正が原稿を壊す」問題を、強調・リンク・見出し・URL と入力を変えて何度も指摘された。

- **実装の前** — 壊してはいけない条件（例: 直した後も構造・リンク・URL が変わらない）と、それを壊しそうな入力の種類を
  一覧にしてユーザに見せる。条件は、ランダムな入力でも自動で確かめる。ランダムな入力には、一覧の種類どうしの組み合わせ
  （隣り合う・入れ子・同じ行に 2 つ）を入れる
- **PR を作る前** — 実装の経緯を知らない別のエージェントに、条件を破る入力を探させる。見つかったら直し、新しく
  見つからなくなるまで繰り返す
- **レビューの指摘を直すとき** — 指摘の例だけでなく、同じ原因で起きるほかの入力も探してから直す。原因・探した範囲・
  見つかったものを報告する。同じ種類の指摘が 2 回目なら、例外を足す前に設計を見直す
- **足したテストを確かめる** — 不具合を直したら、修正をいったん外して、足したテストが失敗することを確かめる（PR #163 では、
  コーパスに語を足しただけで、元の不具合を見つけられないままだった）

## アーキテクチャ

ワークスペース構成と依存方向は**凍結**（逆方向依存を作らない）:

```
setoka-cli → {jabara, setoka-render, setoka-index, setoka-core, setoka-config}
setoka-render → setoka-core, setoka-config, setoka-theme, tankan, amanatsu
setoka-index → setoka-core, mikan       mikan-wasm → mikan
setoka-core → shikuwasa, hebesu, kunenbo
amanatsu → shikuwasa（json）
setoka-config → kabosu（通常依存はこれだけ）
hebesu-cli → hebesu, kabosu, kunenbo（ほかに comrak。setoka-* には依存しない）
（mikan は native/wasm 共通の本体。mikan-wasm はその wasm ラッパで、
トークナイザ・フォーマット・抜粋生成を 1 実装で共有する）
tankan・mikan・mikan-wasm・kabosu・shikuwasa・amanatsu・hebesu・hebesu-cli・jabara・kunenbo は他の setoka crate 非依存の汎用ライブラリ
（tankan・mikan・kabosu・shikuwasa・amanatsu・hebesu・hebesu-cli・jabara・kunenbo は crates.io で公開済み。hebesu-cli は v0.24 Phase 119 で足した（bin: hebesu）。kunenbo は v0.22 Phase 106 で setoka-core の output.rs から切り出した。検索スタックの書き側集約は
mikan::build、読み側クエリエンジンは SearchEngine にあり、
setoka-index はページ抽出とファイル I/O だけの薄い呼び出し側）
```

- **setoka-core** — comrak パース → Document / サイトモデル（nav・TOC・slug・sourcepos・
  lint・リンク検査）。パーサは内部に隠蔽し、公開 API は comrak 非依存
  - `markdown/` の配下が **comrak を触る唯一の場所**（`mod.rs` と記法ごとのモジュール）
  - 配下: `fence.rs`（フェンス情報文字列 = title / 行ハイライト / 行番号 / `file=` /
    `lines=`）・`crossref.rs`（キャプション行の採番と参照補完）・
    `collapse.rs`（`[!NOTE]-` → `<details>`）・`tabs.rs`・`glossary.rs`（`<abbr>`）・`fragment.rs`（` ```include `）
  - 本文の HTML 化（`render_body_html`）は**適用の順序だけ**を持ち、記法ごとの AST の組み替えは各記法の
    モジュールにある（v0.23 Phase 108。10-12 レビューの R6）。組み替えで足すノードは `mod.rs` の `new_node` /
    `new_html_block` / `replace_with_html` で作る（`arena.alloc` や `NodeHtmlBlock` を直に書かない）
  - ほかに `include.rs`（インクルードの読み込みと行切り出し。canonicalize でルート配下強制）・
    `aliases.rs`（エイリアスの正規化と検証）
- **setoka-render** — サイトモデル → HTML（minijinja テンプレート、syntect ハイライト、
  Mermaid 変換、base_url 解決）。数式は comrak math 出力を同梱 KaTeX がクライアント描画
- **setoka-config** — `setoka.toml` を cwd から上方向に探索してプロジェクトルートを確定し、
  kabosu で読んで既定値をマージする
  - `schema.rs` が構造体と既定値
  - `codec.rs` が kabosu の Decode / Encode（`table_codec!` で「キー名 => フィールド」を
    1 行ずつ。**キーを足したらここにも足す** = 忘れると未知キーとして設定エラーになる）
  - `resolve.rs` が読み込み・パス検証・日本語のエラー文言
  - 未知キー・型不一致は位置付きの設定エラー（exit 2）、重複キーは構文エラー
  - 通常依存は kabosu だけ（serde / jsonc-parser / thiserror / tracing は使わない。
    ログは cli の `commands::load_project` が出す）
  - **`--root` 指定時は上方向探索をしない**（探索すると「指定したのに親の
    `setoka.toml` を拾う」事故になる）。指定先に無いときの `ConfigFileNotFound` は
    `find_project_root` 専用の `ProjectRootNotFound` と別物で、**文言に「上方向に探索」を
    含めない**（探索していないため）
- **setoka-theme** — デフォルトテーマを rust-embed でバイナリ埋め込み。プロジェクトの
  `theme/` に同じ相対パスのファイルを置くとファイル単位で上書き
- **tankan** — Mermaid 互換 SSR（sequence / flowchart / class / state / ER / gantt / pie /
  mindmap / timeline / packet → SVG）
  - render_svg が Err を返すと setoka 側が自動でクライアント描画にフォールバックするので
    未対応でも壊れない
  - ただし**図種を足すと「従来フォールバックしていたページが SSR 成功へ変わる」＝
    本文 HTML が変わる**
  - 追随先は tankan 内（`kind.rs::is_supported` / `lib.rs` の mod ＋ match / corpus）
    だけでなく setoka 側の `CACHE_FORMAT_VERSION` とスナップショットも
    （`tankan-add-diagram` スキル参照）

### 凍結した設計判断（docs `development/index.md`「凍結した設計判断」参照。差し替えないこと）

- comrak（Markdown）/ minijinja（テンプレート）/ syntect + two-face（ハイライト、
  CSS クラス出力）/ clap derive ＋ clap_complete（補完は実行時生成のみ・`unstable-dynamic` は
  使わない）/ rust-embed / axum + notify + WebSocket（dev サーバ）
- TOML 設定は自作の kabosu（依存ゼロ。v0.14 で serde + JSONC から移行。
  JSONC の互換読み込みは作らない）
- YAML（frontmatter・openapi / jsonschema）は saphyr（v0.20 Phase 88 で serde_yaml_ng から移行）。
  読み込みと型の解釈は自作の shikuwasa（`crates/shikuwasa/`。v0.22 Phase 102 で setoka-core の yaml.rs から
  切り出した）が行う（下の「1 実装で共有する箇所」）
- rayon（ページ並列化。出力はスレッド数に依らずバイト同一）
- comrak・syntect・two-face は onig（C 依存）を引かないよう **必ず
  `default-features = false`**（Cargo.toml のコメント参照）。`deny.toml` の bans が onig・
  TLS・HTTP クライアントの混入を止める。syntect は `default-fancy` も使わず feature を並べる
  （plist-load・yaml-load が勧告付きの依存を引く。Phase 82）
- **ネットワーク I/O は build / check / dev の既定経路に入れない** — 外部リンク検査は
  `setoka check --external-links` の opt-in で、HTTP は curl へ委譲 = HTTP クライアント・
  TLS を依存に持ち込まない（`commands/extlink.rs`）

### 検索の最重要制約

- index 時（ネイティブ）と query 時（wasm）で**同一トークナイザコード（mikan）＋
  同一モデルバイト**を使う
- 抜粋生成・ハイライトのロジックも mikan に 1 実装で native/wasm 共有する（別実装を作らない）
- `setoka search` はブラウザと同じエンジンを通るので整合検証に使える
- 検索 UI の動作確認は `setoka preview` / `setoka dev` 経由（`file://` では fetch が動かない）

### 1 実装で共有する箇所（片方だけ直さない）

同じ規則を 2 箇所で解釈すると必ずズレるため、意図的に 1 実装へ寄せてある。触るときは対になる側も確認する。

- **特別レンダリング言語** — 言語の集合は setoka-core の `SpecialLang`（mermaid / math / API 仕様）が唯一の定義。
  `is_special_render_lang`（検索のコード除外など）はこれを引き、setoka-render の `highlight.rs::render` の
  ディスパッチは網羅の match で分ける（言語を足すと render のコンパイルが止まる。v0.23 Phase 108 まではコメントで同期させていた）
  - openapi / jsonschema は `SPEC_LANGS` が唯一の定義で、render 側の言語名と amanatsu の `SpecKind` の
    対応（`apispec.rs` の `lang` / `spec_kind`）との一致は speccheck のテストが縛る
- **HTML エスケープ** — setoka-core の `escape_html`（本文の組み立て用）は `amanatsu::escape_html` の写し
  （setoka-core は amanatsu に依存しない）。2 つが同じ結果を返すことは setoka-render の `highlight.rs` のテストが
  確かめる（v0.23 Phase 108）
- **URL 分類** — `linkcheck.rs` の判定と setoka-render `urls.rs` の `UrlResolver::rewrite` を揃える
  - 外部 URL の判定は `urlpath::is_external_url`、フル URL かは `has_url_scheme`（先頭の `scheme://`）。
    **`contains("://")` で判定しない** = `/search/?q=https://…` を外部扱いにして base が付かず、
    リンク検査も飛ばしていた（PR #66 のレビュー指摘）
  - 相対参照の解決 `urlpath::resolve_relative` は `..` が content より上へ出ると `None`。
    リンク検査は warning `link-outside-content`、描画は href を書いたまま残す（v0.20 Phase 91。
    以前は出た分の `..` を捨て、`../README.md` が中の別のページに解決されていた）
- **アンカー採番** — extract_meta / 本文 HTML 化 / extract_plain_sections の
  **3 経路とも全見出しを文書順に** Anchorizer へ通す（片方で見出しを飛ばすと id がずれる）
  - 本文 HTML の見出しは `markdown/heading.rs` の HeadingAdapter が描く（id は見出し自身・
    パーマリンクは末尾に aria-label 付き。comrak の見出し id の既定出力は使わない）。
    採番の入力は comrak と同じ `HeadingMeta::content`。見出しの描画を変えるときは
    ここだけを直し、HTML 文字列の後処理で `class="anchor"` を書き換えない
- **フェンス情報文字列** — `markdown/fence.rs`（描画・検索・lint が共有。
  lint 用に `parse_fence_info_detailed`）
- **外部ファイル参照** — `include.rs`
  - コンテンツインクルードの `file=` と openapi / jsonschema の `file:` が同居し、
    ルート配下強制の同じ規律 `read_under_root` を共有する
  - 本文の解決 `resolve_spec_source`（読み込み口はクロージャで受ける）と参照の検証
    `validate_spec_refs` もここ
  - **仕様の中身の描画と検証は crate amanatsu**（v0.22 Phase 103 で setoka-render の apispec から切り出した）。
    setoka の診断（`spec-error` / `spec-warning`）に変えるのは setoka-render の `speccheck.rs`、描画の警告を
    ページ名付きでログに出すのは `apispec.rs`（amanatsu はログを出さず `Rendered::warnings` で返す）。
    文言は日本語・CSS は setoka のテーマ（`api-spec` など。クラスの一覧は amanatsu の README）
  - 文書の中の `$ref` の指す先は `locate`（amanatsu の `render.rs`）だけが引く（描画と、検査の `refs.rs` が共有。v0.24
    Phase 118）。どこの `$ref` を参照とみなすかは `refs.rs` の `Node::child` の表だけが決め、ファイルの読み込みと検査が共有する
    （例や既定値・`x-` の拡張・知らないキーの中はデータ）。描画で新しいキーの下のスキーマを出すときは、この表にも足す
    （足さないと、その下の別ファイルが読まれない）。`spec-error` は抑制できないので、`$anchor`・途中の `$id` の中も報告しない（`$id` の中の
    別ファイルは、描画のために読む）
  - **フェンスの中身の検査は `collect_rendered_fences` を通す**（Mermaid・API 仕様）。原稿だけを `extract_fence_blocks` で見ると、
    取り込んだ Markdown 断片の中のフェンスが漏れる（PR #156 のレビュー指摘）
- **エイリアス** — `aliases.rs`（render と check）
- **YAML の読み込み** — crate shikuwasa（frontmatter・未知キーの lint は `shikuwasa::parse`、openapi /
  jsonschema は feature `json` の `shikuwasa::to_json`。Phase 88 で作り v0.22 Phase 102 で切り出した）。
  スカラーの解釈（`scalar.rs`）は置き換え前の serde_yaml_ng と同じ境界（`010` は文字列等）。setoka から
  saphyr を直に使わない（下の 3 つを shikuwasa が受け持っている）
  - **saphyr の位置は文字数**（バイトではない）。shikuwasa の `Node::offset` と `Error::offset` は
    バイトに直してある（`load.rs` の `Positions`）
  - **saphyr は別名（`*x`）の展開を数えない** = 入れ子の別名で指数的に膨らむ。`load.rs` の
    `Budgeted` が上限を掛けているので、saphyr の `load_from_str` を直に呼ばない
  - **`early_parse` 無効だと saphyr はキーをスタイルとタグ込みで比べる** = `draft` と `"draft"` を
    別のキーとして通す（後の値が黙って勝つ）。同名キーの重複と、明示のコアタグ（`!!bool "true"`）を
    引用符より先に見るのは `load.rs` の `validate` と `scalar.rs` の `resolve`（PR #55 のレビュー指摘）
  - 文言は日本語（shikuwasa の決めごと。tankan と同じ）。setoka の出力の文言はここから来る
- **dist に出すサイト単位の生成物** — setoka-core `site_output.rs` の `SiteOutput`
  （404.html・llms・sitemap・syntect.css・build_id・`_assets`・`_search`）。書き出し（pipeline）・
  止めた生成物の掃除（`unpublished_outputs`）・check のリンクの有効ターゲットがすべて
  `SiteOutput::emitted` と `setoka_render::output_switches` を通る（10-12 レビューの R1。3 か所が
  別々の一覧で食い違っていた）。**生成物を足すときは `site_outputs!` に variant を足す**
  （`path` / `is_dir` / `emitted` は網羅 match。パス文字列を直に書かない）
  - 出力の記録（`OutputTracker`）には、書く側が出どころ `OutputKind`（ページ・リダイレクト・
    原稿の `.md`・`Site(SiteOutput)`・同伴アセット・`public/`）を申告する（v0.20 Phase 91）。
    build の最後の要約・利用者のファイルが生成したページを上書きしたときの警告・トップページの
    警告（cli の `commands/summary.rs`）はこの記録から作る。**記録をパスの文字列で分類しない**
    （別の一覧を持つと R1 と同じずれが起きる）。記録は 1 ファイル 1 件で、大文字小文字だけ違うパスは
    孤児掃除と同じくファイルの同一性で同じファイルかを判定する（文字列で照合すると、区別しない FS で
    `public/INDEX.html` が生成した `index.html` を上書きしても警告が出ない。PR #69 のレビュー指摘）
  - トップページ・ページ 0 件の警告に添える「原稿がページにならなかった理由」は、ページの読み込みと
    同じ走査で分けた `setoka_core::markdown_census`（読み込み・ignore・シンボリックリンク）とビルドした
    ページから作る。**ファイルシステムを別に調べない**（`is_file()` はリンクを辿るので、走査が読まない
    シンボリックリンクの `index.md` を draft と案内していた。PR #69 の 2 回目のレビュー指摘）
- **診断の収集** — cli の `commands/collect.rs`（check と build の件数の報告が共有。R2）。
  抑制は `Collected::suppress` を通した後でしか読めない。build はルールで絞って数える
  （以前は build が `lint.rules` を直接読み、`lintDisable` が効かなかった）。`Diagnostic` は
  `Rule` を持ち、深刻度はそこから決まる（`Diagnostic::new(rule, rel, span, message)`）
  - **`setoka lint` が評価しないルールは `rules::CHECK_ONLY` に足す**。lint は
    `diag::lint_options(rc, Evaluates::Lint)` でこれを「評価しなかったルール」として渡す。
    足し忘れると lint がその抑制を `unused-lint-suppression` にして終了コード 1 になる
    （PR #68 のレビュー指摘。`route-case-conflict` は Phase 85 からこうなっていた）。
    docs の「setoka check が追加するルール」の節との一致はテストが縛る
- **設定値の検証** — cli の `commands::read_config`（`load_project` と watch 中の読み直しが共有。
  R3）。setoka-core・setoka-render が持つ規則（`synth_page_problem`・`toc_levels_problem`）を
  `setoka_config::load_with` に渡し、位置付きの設定エラーにする。**使う側で不正値を黙って捨てない**
- `comrak_options_keep_footnotes` は fmt / normalize / linkcheck 専用。
  **HTML レンダと extract_meta に使うと壊れる**

### インクリメンタルビルドの層構造

`RenderCtx` / `IndexCtx` の**全フィールド None = 従来のフルビルドと同一動作**（ライブラリ単体テストはこの形。キャッシュ配線は cli 層の責務）。

- **setoka-core** — `cache.rs`（ページ派生物キャッシュ。envKey / routesKey / sourceHash の
  3 層無効化）＋ `output.rs`（出力の記録・出力マニフェスト・孤児掃除のログ。compare-before-write と掃除の実体は crate kunenbo）
- **setoka-render** — `RenderCtx`（cache / outputs / shared）と `RenderShared`
  （watch 間で再利用する minijinja Env・syntect）
- **setoka-index** — `IndexCtx` と `IndexSession`（vaporetto トークナイザの遅延構築・再利用）
- **setoka-cli** `commands/build.rs` — `BuildSession` が上記を束ね、envKey 計算・
  routesKey 設定・マニフェスト保存を行う唯一の場所

- キャッシュするのは高価なページ派生物（メタ・本文 HTML・検索 tf・llms 正規化 md）だけ。
  nav / fst / llms 連結などの集約は毎回全実行する（クロスページ依存を依存解析なしで
  正しく保つための分離。docs `development/internals-build.md` 参照）
- **クロスページ依存を持ち込むときは routesKey へ入れる** — 組み立ては core の
  `SiteModel::routes_key` が唯一の定義（cli とテストが同じ関数を通る）。例:
  `markdown.crossref.numbering: "site"` は先行ページの図表の増減・並び順で後続ページの
  番号が変わるため、各ページの採番開始位置（`crossref_offset`）を含めている

### tankan の設計原則

- **I/O なし・時刻 / 乱数非依存**（wasm32 担保のため。gantt の today 線は意図的に描かない）。
  日付演算は `common/date.rs`（依存なし）
- corpus テストは `crates/tankan/tests/corpus/<図種>/*.mmd` 全件受理 ＋
  代表例の insta スナップショット
- **`Error::Parse` は書き間違いだけに使う**（v0.24 Phase 117）。`setoka check` の `mermaid-syntax` と SSR の警告が利用者に知らせる。
  mermaid では正しいが tankan が読めない書き方は `UnsupportedSyntax` にする。パーサが読めない行をすべて `Parse` で返した後、
  `common/unsupported.rs` の `reclassify` が既知の書き方だけを分け直す（パーサに分岐を散らさない）。正しい図が書き間違いと
  報告されたら、ここに書き方を足し、`tests/corpus/fallback/` に例を置く
- **SVG のテーマ追従は `<style>` ＋ CSS 変数方式**（SVG 属性内の var() は仕様上不可）
- **ユーザ指定色はインライン style 属性で直接埋める**（flowchart / state / ER / class の
  classDef / class(cssClass) / `:::` / style）
  - テーマ非追従が正。`<style>` 追記方式は同一ページの複数 SVG でルールが衝突するため不可
- パース・マージ・解決・属性生成・fill 明度からの文字色自動選択は `common/style.rs`
  （`Style` / `StyleCollector` / `box_attr` / `line_attr` / `text_attr`）に 1 実装で集約し、
  各図種パーサは薄いアダプタで呼ぶ
- 原文の前置き行（`%%{…}%%`・frontmatter の区切り・`%%` のコメント）の飛ばし方は `common/lines.rs` の `lines`、
  SVG のルート要素は `common/svg.rs` の `write_root_open` に 1 つずつある（v0.23 Phase 110。図種の判別の
  `kind.rs` も `lines` を通る）。図種を足すときは写さずにこれを使う。frontmatter の `title:` の値の読み方は
  図種ごとに違う（引用符を外すのは packet だけ）

## リリース手順（vX.Y.Z）

- **setoka 本体** — 手順と罠は **`release` スキル**に集約（マイナーとパッチで ROADMAP.md の
  書き方が違う・**タグは打った時点の main を切り出す**ので機能コミットをタグの後に
  積まない等）
- **互換性の約束** — `docs/content/reference/compatibility.md`（v0.21 Phase 95）。設定キー・コマンドと
  フラグ・`--format json` のキー・診断ルールの名前を消す・改名する変更はマイナー版だけで、
  `--format json` のキーはマイナー版でも消さない。リリースノートの「非互換と注意」はこのページの
  対象を見て書く（`release` スキル）
- **汎用ライブラリ（tankan / mikan / kabosu / shikuwasa / amanatsu / hebesu / hebesu-cli / jabara / kunenbo）** — setoka のリリースと非同期。手順は
  **`publish-crate` スキル**（kabosu は publish 前に fuzz 必須。amanatsu は crates.io の
  shikuwasa に依存するので、shikuwasa の版を上げたら先に shikuwasa を publish する）
  - fuzz.yml は 4 crate の対象（kabosu 3・mikan のシャード・shikuwasa の `parse`・tankan の `render_svg`）を
    週 1 回実行する
    （v0.20 Phase 92）。合否は artifact と終了コードで決め、tankan の panic だけは最後まで実行できたら
    （終了コード 0）受け流して件数を出す（ハング・メモリ超過・0 以外の終了は必ず失敗。panic があるだけで
    終了コードを見ないと、OOM killer 等で artifact を残さず止まった実行を成功にする。PR #81 のレビュー指摘）。制限の値は fuzz.yml の `env` の 1 か所。mikan の種
    `fuzz/seeds/shard/` は `FORMAT_VERSION` を上げたら書き直す（mikan のテストが照合する）
- **公開しない crate** — mikan-wasm と setoka 本体の crate は `publish = false`
  （本体を公開する将来構想は ROADMAP.md）

## 罠・注意点

### ビルドとキャッシュ

- CLI の実機確認前に `cargo build -p setoka-cli` を忘れない。`cargo test` は setoka-cli の結合テスト
  （`crates/setoka-cli/tests/`）のために `target/debug/setoka` を作り直すが、`-p` でほかの crate だけを
  試したときは**作り直さない**（v0.22 Phase 101 より前は `cargo test --workspace` でも作り直さなかった）
- `setoka build` / `dev` は常時インクリメンタル（`.setoka/cache/`）
  - キャッシュ起因の不具合を疑うときは `--force`（または `.setoka/cache/` 削除。いつでも安全）
  - **`--force` / `.setoka` の削除は出力マニフェストも消す** = `output.clean = false` だと孤児掃除の
    材料が無くなる。設定で止めた生成物（原稿の `.md`・llms・sitemap・syntect.css・build_id）は
    記録に頼らず `setoka_render::unpublished_outputs` と今回書いたものの差で消す（PR #42 の指摘）。
    一覧は `SiteOutput` から作るので、生成物は variant を足せば掃除にも載る（上の「1 実装で共有する箇所」）
  - 止めた `_search/` は中のファイルを `output::list_files_under` で列挙し、同じく今回書いたもの
    以外を消す。**ディレクトリごと消す・中に今回書いたものがあれば丸ごと飛ばす、のどちらもしない**
    （public/_search/ の利用者のファイルを消す / 索引が残る。PR #42 の再レビューの指摘）
  - **孤児掃除は旧パスが今回書いたパスと「同じファイル」なら消さない**（`remove_orphans`。
    判定は same-file = dev / inode・ファイル ID。Phase 85）。大文字小文字を区別しない FS で
    `Guide.md` → `guide.md` と改名すると、文字列の差分だけでは今回の出力を消す。逆に
    **文字列の大文字小文字を無視して判定しない** = 区別する FS（Linux）で旧出力が残り、
    マニフェストから落ちて二度と掃除されない（PR #29 のレビュー指摘）
  - **キャッシュ内容の意味が変わる変更**（本文 HTML の生成ロジック・検索 tf の重み等）では
    `setoka-core/src/cache.rs` の `CACHE_FORMAT_VERSION` を上げ、隣の `CACHE_FINGERPRINT` も書き直す。
    setoka-cli のテスト `キャッシュの中身が変わったら版を上げる` が、記法を一通り使う試験用のプロジェクトを
    ビルドしてキャッシュの中身の SHA-256 を照合するので、上げ忘れは CI で落ちる（失敗時に書き直す値を
    出す。v0.20 Phase 93・10-12 レビューの R9）。依存の更新で出力が変わったときも同じ
- **本文 HTML のキャッシュは、描画中に読んだ外部ファイルの記録（`FileDeps`）と一緒に持つ**（v0.24 Phase 116。
  `PageCacheEntry::body_deps`）。**描画中にファイルを読むコードを足すときは `FileDeps` の `read_*` を通す**（直に読むと、
  参照先を変えても古い本文が残る）。記録は core の断片の展開（`RenderedBody::file_deps`）と setoka-render のコード
  ブロック（`PageCodeRenderer::file_deps`）の 2 か所にあり、`pipeline.rs` が合わせて見る。読めない参照があるページと、
  外部ファイルを読んで警告が出たページはキャッシュしない（2 回目から警告が黙るため）。描画中に警告を出すコードを足すときは、
  出したことを `PageCodeRenderer::warned` か `PageUrls::warned` に残す（リンク切れの警告を見落としていた。PR #154 のレビュー指摘）
- **検索 tf のキャッシュはページ source ハッシュ ＋ インクルード参照先の内容ハッシュで
  判定する**（`PageCacheEntry::search_deps_sha256`。参照先だけの編集で検索結果が古いまま
  残る不具合の修正）
  - **参照先ハッシュを `source_sha256` へ畳み込んではいけない** = `BuildCache::store` が
    エントリを丸ごと作り直し、meta / body / llms まで巻き添えで毎ビルド全ミスになる
- **ログのサブスクライバは `log_internal_errors(false)` 必須**（`main.rs`）。
  `tracing_subscriber::fmt()` の既定は true で、stderr への書き込み失敗時に同じ stderr へ
  `eprintln!` して panic する = `setoka build 2>&1 | head` のように読み手が先に閉じると
  ビルドが途中で落ち、`--force` なら dist を作り直した後なので `_search` が消えたままになる
  （`-q` / `-v` は `GlobalArgs` → `log_filter` で解決し、`RUST_LOG` より優先する）

### comrak

- **AST を構造変更するときは「走査で集めて後段で適用」する**
  - `descendants()` のイテレート中に木を変えると *tree modified during iteration* でパニック
  - 段落 → `HtmlBlock` 化は**子を先に detach しないと** `InvalidChildType` でパニック
    （HtmlBlock は子を持てない。`markdown/mod.rs` の `replace_with_html` が切り離してから差し替える）
  - URL 書き換えのような**値の変更だけ**は走査中で安全
- **本文中の `<abbr>` 化（用語集）は `render_body_html` のほかの適用（1〜6）がすべて終わった後**に行う
  - この順序ならキャプション段落とコードブロックは `HtmlBlock` へ差し替え済みで除外が無料
  - 前段で集めると**後で子を detach される段落のノードへ `insert_before` することになり
    置換が静かに消える**
  - 画像の `alt` を除外するのは整合性上の必須条件（comrak が alt を生 HTML 不可の文脈で
    描くため `alt="&lt;abbr …"` に化ける）
- comrak の API: `render.r#unsafe`（unsafe_ ではない）/ 見出し id の接頭辞は `header_id_prefix`
  （`header_ids` は無い）/ `format_html` 系は fmt::Write（String）出力 / 1.x のノードの構造体は
  `#[non_exhaustive]` なので `NodeHtmlBlock::new` などで作ってからフィールドを書く（構造体の式で書けない）
- **comrak は 1.2.0 に固定している**（v0.23 Phase 111。Cargo.toml の `=1.2.0` と dependabot の ignore）。
  1.3.0 の整形は脚注のラベルの `$` を整形のたびにエスケープし直し（冪等でない）、複数行のインライン数式を
  1 行にし（TeX の `%` のコメントで意味が変わる）、情報文字列の `&` を `&amp;` にする。1.4.0 はさらに、強調の
  前後の文字を数値文字参照に変えるときに `cjk_friendly_emphasis` を見ず、日本語の原稿を壊す（1.5.0 も同じ。v0.24 Phase 121）。整形を見送っても原稿のまま返るので、
  「整形で変わらない」テストは `format_test` の `assert_kept`（必ず変わる行を足す）で確かめる。上げるときは
  dependency-update スキルの「手で上げる依存」
- **拡張 `math_dollars_block` は使わない**。`$$x + y` の次の行の `$$` をブロック数式の開始として読み、後ろの本文を
  巻き込む（PR #134 のレビュー指摘）。数式が有効なとき、整形は文中の `$` をすべて `\$` にする（用語集の見出しの
  `escape_heading` も合わせている）

### watch と dev サーバ

- **`dev` / `build --watch` はプロジェクトルート全体を監視する**（インクルード `file=` の
  参照先が content 外にもあるため）
  - **出力ディレクトリの除外は必須** = 外すと「再ビルド → 変更検知 → 再ビルド」の
    無限ループになる
  - 隠しディレクトリと `build.watch_ignore` の glob も除外する（`jabara/src/watch.rs` の
    `WatchIgnore`。glob 判定は setoka-core の `IgnoreMatcher` を**述語で**渡す =
    server は setoka-core を知らない）
  - **除外はイベントのフィルタで監視登録は減らない**（notify にパス単位の除外が無い）
  - **イベントは種類でも絞る** — Linux の inotify は開いた・読んだだけのイベントも届け、
    絞らないとビルドが原稿を読むたびに再ビルドして止まらない（macOS では起きないので
    気付きにくい）。種類を捨てる debouncer（notify-debouncer-mini 等）を戻さない
  - **監視スレッドの panic は main の `catch_unwind` に届かない** — `watch` が受けて
    `WatchFailure` で `serve` に知らせ、配信ごと止めて exit 2 にする
- **panic hook の中で終了させない**（`main.rs` の `install_panic_hook`）。hook は
  `catch_unwind` で回収する panic でも先に呼ばれるので、exit すると Mermaid 描画・
  comrak 整形の回収（`setoka_core::recover`）が動かなくなる。回収区間の出力抑制は
  スレッドごとの印（`is_recovering`）で行い、hook の差し替えで黙らせない
- **watch 中の `setoka.toml` 変更は取り込むが、監視・配信の前提になる設定は起動時固定**
  （`build.rs` の `WatchBuild` / `StartupSettings` / `pin_restart_only`）
  - `output.dir` を差し替えると新しい出力先が監視除外から外れて無限ループになるため、
    `output.dir` / `base_url` / `dev.host` / `dev.port` / `dev.live_reload` /
    `dev.allowed_hosts` / `build.watch_ignore` は警告だけ出して起動時の値を使う
  - **サーバや監視スレッドへ起動時に渡す設定を増やしたら `StartupSettings` に足す**。配信
    （`preview::serve_dist`。dev / preview / build --watch が共有）はこの値から組み、
    `pin_restart_only` の分割代入はワイルドカード無しなので、差し戻しを書くまでコンパイルが止まる
  - `dev.host` / `--host` は `setoka_config::BindAddr`（IP アドレスだけ。読み込みの時点で検証）
- **dev / preview の Host / Origin の検査は IP アドレスを通すのが仕様**（`jabara/src/host.rs`。
  Phase 83）。DNS リバインディングはドメイン名を使うので、拒否するのは `localhost`・
  `*.localhost`・IP 以外で `dev.allowed_hosts` に無いホスト名だけ（`dev.host = "0.0.0.0"` で
  LAN の IP から開く使い方を壊さない。Vite と同じ考え方）。検査は Router の最後の
  `layer` で全経路に掛けるので、**経路を足すときは layer より前に足す**。WebSocket は
  Origin も照合し、Origin の無い接続（ブラウザ以外・テスト）は通す
- **配信と監視は crate jabara**（v0.22 Phase 105 で setoka-server を改名して切り出した）。jabara の文言は setoka の
  コマンドや設定に触れないので、setoka の案内は setoka-cli の `commands/preview.rs` の `serve_dist` が足す:
  403 の応答の案内（`ServeOptions::forbidden_hint` = `setoka.toml` の `[dev] allowed_hosts`）と、ポートが使用中の
  ときの `--port` の案内（`ServerError::PortInUse` を setoka の文言に変える）。どちらも v0.22 Phase 105 より前と
  同じ文言。ライブリロードの経路はテーマの `livereload.js` が繋ぐ jabara の既定（`/__livereload`）のまま。
  `ServeOptions` は `ServeOptions::new` で作る（`#[non_exhaustive]`）
- jabara（旧 setoka-server）の serve テスト・setoka-cli の `commands/extlink.rs` のテスト（ローカルにサーバを立てる）・
  setoka-cli の `tests/serve.rs` は TCP バインドするため、サンドボックス内では PermissionDenied で落ちる
  （コード起因ではない。verify スキルのテストの手順はサンドボックスの内と外に分けてある）
- **CLI の結合テストは `crates/setoka-cli/tests/`**（v0.22 Phase 101。ビルドした setoka を子プロセスで動かす。
  CI の test-cross で Windows・macOS でも動く）。共通部分は `tests/common/mod.rs`
  - HTTP は std の `TcpStream` で取る（deny.toml が HTTP クライアントの crate を禁止している）
  - **子プロセスのログはプロジェクトルートの外に置く** = `dev` / `build --watch` はルート全体を監視するので、
    中に置くとログを書くたびに再ビルドが続く
  - 再ビルドは dist や配信の中身が変わるまで上限付きで待つ（固定の時間で待たない。ログの文言で判定しない）。
    配信が始まった時点で監視は始まっている（`dev` / `build --watch` は notify への登録を終えてから待ち受ける。
    `jabara::watch` は登録を済ませてから返る）
- **監視の隠しディレクトリ判定は監視ルートからの相対パスで行う**（`WatchIgnore::is_ignored`）。
  イベントは絶対パスで届くので、全構成要素を見るとルートの祖先（`~/.config/notes/`・
  `.claude/worktrees/…`・`tempfile::tempdir()` の `.tmpXXXX`）に `.` 始まりがあるだけで
  dev が黙って再ビルドしなくなる

### 検索インデックスと wasm

- **フォーマット追加は `serde(default)` で足し、`FORMAT_VERSION` を安易に上げない**
  - `manifest.json` は毎回フェッチされるのに `search_bg.wasm` は `_search/` の固定 URL で
    HTTP キャッシュに残るため、**再デプロイ直後の再訪問者が「新 manifest ＋ 旧 wasm」に入る**
  - bump するとそこで `VersionMismatch` になり検索が全停止する（据え置けば新機能が
    出ないだけの縮退で済む）
- 同じ理由で **wasm の既存メソッドのシグネチャは変えず新メソッドを足す** — 引数を足すと
  旧 wasm が黙って無視して「効いていないのに効いたつもりの結果」を返す
- **スコアの計算は wasm（mikan の engine）に置き、索引の側は材料を足すだけにする**（Phase 89 の
  タイトル一致の倍率 = manifest の `docTitleTerms` を `serde(default)` で足した）。古い wasm は
  新しい項目を読まず、倍率が掛からないだけで済む
- **mikan を変えたら検索 wasm を作り直す**（CI の `search wasm inputs` が `wasm-inputs.sha256` と
  照合して落とす。mikan の版を上げただけでも落ちる = wasm のバイトも通知も変わるので作り直す）
- **`search.dictionary` のモデルの形式は、索引の組み立ての最初に必ず確かめる**（setoka-index の `builder.rs` が
  `Tokenizer::check_zstd_model_bytes` を呼ぶ。v0.23 Phase 114）。索引のキャッシュがすべて当たるとトークナイザを作らないので、
  確かめないと読めない形式（vaporetto 0.6 以前）のモデルを dist へ写し、ブラウザの検索だけが止まる

### テーマ（JS / CSS / テンプレート / 埋め込み）

- **「外側クリックで閉じる」判定に `ev.target.closest()` を使わない**。`ev.composedPath()` で判定する
  - イベントリスナーの実行ごとにマイクロタスクが処理されるため、**ハンドラ内の再描画で
    押した要素が DOM から外れた後に document へバブリングする**ことがある
  - 外れた要素の `closest` は必ず null になって誤判定する（絞り込みチップと
    「さらに N 件を表示」の両方が踏んだ）
- **`display` を指定する要素には `[hidden]` の指定を必ず添える**（`.foo { display: flex }` は
  UA の `[hidden] { display: none }` を上書きしてしまう）
- **`base.jinja` の 2 つのインライン script は外部 JS 化しない**（head の FOUC 回避 /
  サイドバーのスクロール位置復元）
  - どちらも**最初のペイントより前**に走る必要があるため
  - それ以外のテーマ JS は従来どおり `static/js/` の外部ファイル
- **ダーク定義は 2 系統**（Phase 79）: 明示の選択 `html[data-theme="dark"]` と、選択が無い
  ときの OS 追従 `@media (prefers-color-scheme: dark)` の `html:not([data-theme])`
  - **`data-theme` を付けない状態が「OS の設定に従う」**。FOUC 回避の script は保存済みの
    選択があるときだけ付ける（OS の値を書き込むと JS 無効で効かず、OS 側の切替にも追従しない）
  - theme.css の手書きの 2 ブロックは同じ中身にする（setoka-theme のテストが縛る）。
    syntect.css と `css_vars_dark` は `css.rs` の `dark_two_ways` が 2 系統を出す
  - JS で配色を判定するときは「`data-theme` があればそれ、無ければ `matchMedia`」
    （`theme.js` / `mermaid-init.js`）
- **テンプレートに渡す構造体は `minijinja::value::Serde` で包む**（minijinja 3 は `context!` が `Into<Value>` だけで変換し、
  serde は feature `serde` と `Serde` の明示が要る。v0.23 Phase 112）。包み忘れるとコンパイルが止まる。テンプレートから
  見える値の形は 2 系の serde の変換と同じ（docs と雛形のサイトの HTML がバイト単位で同じことを確かめた）
- minijinja はデフォルトで属性中の `/` をエスケープするため、テンプレートの URL 値には
  **自前の `| url` フィルタ**（`setoka-render/src/templates.rs`）を通す
  - **`| url` は HTML 属性専用**（`&` を `&amp;` にする。生のままだと `&copy;` を
    パーサがデコードして別の URL になる）。`<script>` 内の文字列は実体参照がデコード
    されないので **`| url_js`**（`&` を残す）を使う。文脈で使い分ける
  - `| safe` は `page.body`（レンダ済み HTML）・`site.footer_html`（`site.footer` を
    `setoka_core::render_inline_markdown` で描画した HTML。本文と同じく書き手が書いたもの。Phase 90）・
    `theme_css_vars`（`css.rs` で検証済み）だけに残す
  - 設定に書いたリンク（`site.favicon`・`site.header_links`・フッターのリンク）は
    `pipeline.rs` の `site_link_url` が base を前置する（`site.logo` と同じ規則。外部 URL・
    `mailto:` はそのまま）。`header_links` の `javascript:` 等は codec が設定エラーにする
  - **URL 値へ `| safe` を使わない** = setoka は slug 化をせずファイル名がそのまま
    route → URL になるため、引用符や `<` を含むファイル名で属性・`<script>` を抜けられる
    （`<script>` 内は実体参照がデコードされないので HTML エスケープでは直らない）
- rust-embed は debug ビルドだとテーマをファイルシステムから読む（テーマ編集が再コンパイル
  不要で反映される一方、debug バイナリ単体を別マシンへ持ち出すとアセットを見失う）。
  リリースビルドは常に埋め込み
  - **埋め込みフォルダへの新規ファイル追加は cargo の再コンパイル判定に載らない**ため、
    setoka-theme は build.rs の `rerun-if-changed=assets` で監視している
  - これが無いと「debug では動くのに release が古い埋め込みを使い回して template not found」
    になる。埋め込み crate を増やすときは同じ build.rs を付けること
- `setoka-index`（rust-embed で `assets/search/` を埋め込む）にも同じ build.rs がある
  （Phase 81 で `THIRD-PARTY-LICENSES.txt` を足すときに付けた）。**埋め込み crate を増やすときは
  同じ build.rs を付ける**
- テーマの `static/` 配下は全部 `dist/_assets/` へ出るので、開発用の記録は `#[exclude]` で
  埋め込みから外す（`static/vendor/README.md`。ワークスペースの rust-embed は `include-exclude`
  feature 付き）

### 合成ページ

- **合成ページ（`Page.origin` が `PageOrigin::Generated(GeneratedKind)` = 用語集・検索結果ページ）は
  「リンク先としてだけ」有効にする**
  - `build_site_model` と `build_source_pages` の両方に混ぜてあるので route 衝突検査・
    linkcheck のターゲット・routesKey は追加の配線なしで有効になる
  - ただし **合成ページには原稿のファイルが無い**。原稿のパスは `PageOrigin::File` だけが持ち、
    `Page::source_file()`（`Option<&Path>`）か `setoka_core::source_pages`（原稿のページとパスの組）
    からしか取れない（v0.23 Phase 109。10-12 レビューの R7。以前は `page.src` が実在しないパスで、
    fmt / lint --fix が除外を忘れると `content/glossary.md` を新規作成した）
  - lint・整形差分・診断のリンク元・集計行のページ数など、**原稿を扱う処理はページの一覧を
    `source_pages` でたどる**（否定のフィルタ `!is_generated()` を書かない）。1 ページについての条件
    （編集リンク・読了時間・nav の並び順）は `is_generated()` のまま
  - **集約（nav・検索索引・sitemap・ページ単位 .md）に載せるかは種別で違う** —
    用語集は載る・検索結果ページは載らない
  - 判定は `Page::in_nav / in_search_index / in_sitemap / emits_page_md` に集約してあり、
    呼び出し側で kind を直接見ない（llms だけは合成時に `frontmatter.llms = false` を
    立てて既存フィルタに乗せる）
  - **`emits_page_md(site_page_md)` はサイトの `llms.page_md` を引数で受ける**（core は設定を
    知らない。frontmatter `pageMd` も中で見る。Phase 83）。`.md` の書き出し・コピーボタンの
    `data-md-url`・llms.txt のリンク先の 3 か所がこれを通るので、呼び出し側で設定や
    frontmatter を直接見ない（1 か所だけ見ると「.md は無いのにリンクが .md を指す」になる）
  - 診断文面の設定キー名は `GeneratedKind::config_key()` が唯一の定義

### 出力先への書き込み

- **出力ディレクトリ（と `.setoka`）への書き込みは `setoka_core::output::write_under`、
  削除は `remove_dir_all_under` を必ず通す**（`root.join(rel)` ＋ `fs::write` を直に書かない）
  - 両者が `resolve_output_rel`（rel の字句検証）と `ensure_no_symlink_under`
    （経路のリンク検査）を内包している
  - `Path::join` は絶対パス引数で左辺を捨て `.` はファイルシステムが吸収するため
    文字列比較では防げない
  - **リンク検査は基点自身と出力ツリーの内部まで見る**（`dist/guide -> /outside` があると
    書き込みも孤児掃除もリンク先へ抜ける。基点自身がリンクなら配下をいくら検査しても無意味）
  - 逆に**基点の祖先は見ない** — macOS の `/tmp -> private/tmp` があり、`current_dir()` は
    解決済みパスを返すのでプロジェクトルート自身は常に実体
  - `output.dir` 自体の字句検証（ルート外・`input.dir` / `public` / `theme` / `.setoka` との
    重なり）は `setoka-config` の `load`（唯一の変換点）にある
- **書き込みの関数の実体は crate kunenbo**（v0.22 Phase 106 で output.rs から切り出した）。setoka の crate は
  `setoka_core::output` の再エクスポートを通す（ディレクトリの作成は `create_dir_all_under`、1 ファイルの削除は
  `remove_file_under`）。出力の記録（`OutputTracker` / `OutputKind`）とマニフェストは setoka-core に残した。
  kunenbo はログを出さないので、孤児掃除の警告は `output::remove_orphans` がコールバックで受けて切り出しの前と同じ
  文言・target（`setoka_core::output`）でログに出す
- **書き込みの口は clippy で縛っている**（ルートの `clippy.toml` の `disallowed-methods`。10-12 レビューの R8）。
  std::fs・tokio::fs の書き込み・削除・作成（リンクの作成・`set_permissions` を含む）と、経路を検査しない
  `kunenbo::write_if_changed`（`setoka_core::output` からは再エクスポートしない）を直に呼ぶと CI の clippy が落ちる。許しているのは kunenbo（crate 全体）・
  `setoka new` の雛形の書き出し（関数に `#[expect(…, reason)]`）・テストのコード
  （crate のルートの `cfg_attr(test, …)` と結合テストのファイルの先頭）だけ。**新しい書き込みのために allow を足さない**。
  mikan も v0.23 Phase 114 から縛りに入っている（それまでは crate の `clippy.toml` で外していた）

### fmt と診断

- `setoka fmt` の不変条件: 本文は format_commonmark の正規形・**frontmatter は生テキストを
  バイト温存**・冪等・差分なしなら書き込まない（mtime 温存）
  - **冪等は整形を繰り返して保証する**（`markdown::format_document` が出力を整形し直し、変わらなくなるまで。
    上限 4 回）。comrak の整形は 1 回で正規形にならないことがある（1.2 の空行の無い定義リスト・数式の直後の
    文字参照。PR #134 のレビュー指摘）。1 回だけの整形に戻すと `fmt` の直後の `fmt --check` が差分を出す。
    上限までに変わらなくならないページ（情報文字列の `&amp;amp;…` は 1 回ごとに 1 段ずつ外れる）は、パニックと同じく
    警告を出して原文のまま返す（上限で止めた結果を書かない）
  - **改行コードは原稿のまま**（`format_document` は LF にそろえて整形し、`LineEnding::of` で
    原稿の改行コードへ戻す）。整形差分の判定は `same_ignoring_line_endings` を通す（fmt と
    check の 2 か所。`==` で比べると、Windows の git が CRLF で取り出した原稿がすべて差分になる。Phase 87）
  - **原稿の改行コードへ戻すのは frontmatter の後ろだけ**。frontmatter は原稿の同じ範囲の
    バイト列をそのまま使う（`original_of_lf`）。全文を戻すと LF と CRLF が混ざった属性行が
    そろってしまう（PR #54 のレビュー指摘）
  - **整形で表示が変わるページは整形しない**（`format_document` が、整形の前後の HTML・列の数を超えた表のセル・
    表記ゆれの検査の結果（hebesu と用語辞書）・抑制コメントの対象を `first_loss` で確かめる。確かめる側は、整形と同じ構文木（参照の無い脚注も残す）で見る。v0.24 Phase 120）。comrak の整形が、隣り合う強調や `[` に続く URL などを壊すため。壊れる書き方を 1 つずつ除く方法に
    しない。`crates/setoka-core/tests/format_corpus.rs` が、決まった種から作る 2,000 件と docs・雛形の原稿で確かめる。
    整形や comrak の版を変えたら、`FORMAT_CORPUS_SEED` と `FORMAT_CORPUS_COUNT` で種と件数を変えて広く試す
- **原稿への書き込みは `commands::rewrite_source` を必ず通す**（fmt / lint --fix。Phase 85）。
  一時ファイル → rename・パーミッションの引き継ぎ・読み込み後に変わった原稿は書かない、の 3 つを
  内包している。`fs::write(src, …)` で原稿のパスへ直に書かない。**一時ファイルを固定名で作らない** =
  `create_new` で排他的に、Unix では作成時から 600 で作る（固定名へ書くと置かれたリンクを辿る・
  既定の権限で作ると本文を書いてから権限を戻すまで他人が読める。PR #47 の指摘。rename の
  行き先の一時名も、まだ何も無い名前を選ぶ）。実体は kunenbo の `rewrite_file`（v0.24 Phase 119。hebesu-cli と共有する）
- **fmt の独自記法温存は fmt 経路限定**
  - format_commonmark は `{#fig:x}` を `{\#fig:x}` へ、`[!NOTE]-` を `[!NOTE] -` へ変えるので
    `restore_setoka_syntax` が書いた形に戻すが、これを呼ぶのは `format_document` だけ
  - `normalize_markdown`（llms-full.txt）は復元しないため、**llms-full.txt にエスケープ形が
    出るのは仕様**（バグと誤認して直さない）
- fmt / lint / check は **draft ページも対象**（build_source_pages）。build_site_model は
  従来どおり draft を除外する
  - nav を作らないので `crossref.numbering: "site"` でも診断時のラベル番号はページ内番号のまま
- **表記ゆれの検査（全角英数・半角カナ・長音符・用語辞書）は crate hebesu**（v0.22 Phase 104 で lint.rs から
  切り出した。依存ゼロ）。setoka-core の `lint.rs` は Markdown からテキストを取り出して渡し、結果を診断（位置・文言・
  `fix`）に変えるだけ（`wording_diagnostic`）。文言は hebesu のもので、`term-variant` だけ「（lint.terms）」を足す。
  ルールの名前は hebesu の `Rule::name` と同じ（lint.rs のテストが縛る）。長音符のゆれは `ChoonTally` に全ページの
  テキストを足して集計する
  - **hebesu-cli（bin: hebesu）は `setoka lint` と同じ結果にする**（v0.24 Phase 119）。comrak の拡張は setoka-core の
    `comrak_options` とそろえる（`crates/hebesu-cli/src/text.rs`）。片方の拡張を変えたら、もう片方も直す。
    `crates/hebesu-cli/tests/markdown/` の例を両方のテストが読む
  - **自動修正は、直した原稿を解析し直し、構造と文章の場所が同じときだけ当てる**（`Outline` と `apply_edits`。PR #161 のレビュー指摘）。
    壊れる書き方を 1 つずつ除く方法に戻さない（除外は漏れる）。setoka だけの書き方（図表のキャプションなど、comrak の構文木に
    出ないもの）を足したら、setoka-core の `Outline` でも見る

### docs サイトと CI

- `docs/` はこのリポジトリ自身のドキュメントサイト（setoka プロジェクト。`docs/setoka.toml` が
  ルート）
  - **リリースのタグ（`v*`）の push** で `.github/workflows/docs.yml` が GitHub Pages へ
    デプロイする（Phase 84。main から公開すると配布中の版より docs が先に進む）。
    main と PR では ci.yml が check・build・SSR フォールバック検出だけを検証する
  - **リポジトリルートから `--root docs` で実行する**（`cd docs` しない。ci.yml・docs.yml・
    docs-links.yml・`verify` スキルすべて。出力は `docs/dist/`）。cwd からの上方向探索の
    経路は scaffold の e2e が検証する
  - 原稿は `setoka fmt` の正規形・表記は長音符なし（`lint.terms` 準拠）で書く
- **docs のゲートは `scripts/docs-gates.sh` にまとめてあり、docs の原稿と結合している**（新機能ごとに `grep` を 1 行足す運用。
  ci.yml の docs ステップと `verify` スキルはこのスクリプトを呼ぶだけ = ゲートはスクリプトにだけ書く。v0.22 Phase 107）
  - `docs/setoka.toml` の `[markdown]` とその下の表（`[markdown.…]`）は、原稿（`docs/content/guide/code-and-math.md`）が
    インクルードの `lines=` で引用している（書き方の例も同じ範囲）。引用と例の範囲がそろっているか・その範囲がこれらの表を漏れ
    なく・余分なく指しているか・docs をビルドしたときのキャプションがその範囲かは、setoka-cli の結合テスト
    （`crates/setoka-cli/tests/docs_excerpt.rs`）が確かめる。原稿は setoka の情報文字列の読み取り（`collect_include_specs`）、
    TOML は kabosu で読み、描画したキャプションから取り出した範囲を原稿の `lines=` と直接比べる（期待値を描画と同じ
    `IncludeSpec::default_title` で作ると、その関数の回帰を見逃す）（行を動かすと、テストのメッセージが直す場所を示す）。
    **シェルの正規表現や awk で原稿や TOML を読んで同じことをしない**（属性の順・値の引用符・複数行の文字列・エスケープした
    キーなどで setoka の読み方とずれ、PR #114 のレビューで 6 回直した）
  - 公開する crate（`publish = false` の無いもの）が docs の「開発者向け」・この CLAUDE.md の汎用ライブラリの一覧・
    `publish-crate` スキルの表・ci.yml の package の検査にそろって載っていることも、このスクリプトが照合する
  - **雛形 deploy.yml を変えたら `docs/snippets/deploy.yml` へ写す**（docs は雛形を docs のルートの
    外から `file=` で取り込めないので写しを置いている。v0.20 Phase 91）。ci.yml の `scaffold actions pins` が
    バイト一致と、PR 検証の例 `docs/snippets/pr-check.yml` の actions の SHA・setoka のインストール手順
    （コメントを除く）が雛形と同じかを照合する
- **ブラウザ側のスモークテストは `tests/browser/`**（ci.yml の `browser` ジョブ。Playwright。v0.22 Phase 100）。
  docs サイトは図が `backend = "ssr"` なので、client 描画の図と KaTeX は `setoka new` の雛形から作った
  サイトで確かめる。テーマ・検索の JS・雛形の「記法の例」を変えたらテストも直す。Node はこのテストだけに使い、
  setoka のビルドには持ち込まない（Playwright の版は `tests/browser/package.json` の完全一致の指定と
  `package-lock.json`。入れるのは `npm ci`。版を上げたら lock も作り直してコミットする）。
  Node の major は CI の `node-version` と開発コンテナ（`.devcontainer/Dockerfile` の `NODE_VERSION`）でそろえる
- **ci.yml の check ジョブは `target/package` を消してからキャッシュする**（`drop target/package
  before caching`）。Swatinem/rust-cache の掃除が `target/` の下をたどって kabosu のソースの `tests/` を
  テスト用のプロファイルとみなし、await せずに開いて ENOENT の注記を出す（キャッシュが完全一致しない
  run だけ。ジョブは失敗しない）。`cargo package` の出力を使う検査はこの手順より前に置く
- **文書とコメントが指す参照先は `scripts/check-doc-refs.sh` が照合する**（ci.yml の check ジョブ。
  v0.20 Phase 93）。リポジトリのパスをバッククォートで書く・`<名前>` スキルと書く・ROADMAP「…」/
  CLAUDE.md「…」で節を指すと照合の対象になるので、ファイルや節の名前を変えたら参照も直す。
  リリース済みの版の内訳とレビューの記録は `ROADMAP-history.md`（ROADMAP.md は今の版・候補・各版 1 行）
- **`scripts/*.sh` は macOS 標準の Bash 3.2 でも動くように書く**（verify スキルがホストで呼ぶ）。
  Bash 3.2 は `$var」` の日本語のバイトを変数名に含めて `set -u` で unbound にするので、日本語が続く変数は
  `${var}` と囲む。`mapfile`・`readarray`・連想配列（Bash 4 以降）は使わない。ci.yml の
  「scripts の Bash 3.2 互換」が grep で縛る（v0.20 Phase 93。PR #85 のレビュー指摘）
- **ci.yml の否定ゲートに `! cmd` を書かない**
  - GitHub Actions の `bash -e` でも `!` で反転したコマンドは errexit の対象外で、失敗しても
    次の行へ進む（= ゲートになっていない）
  - `if cmd; then echo "…" >&2; exit 1; fi` の形で明示的に落とす
  - **ゲートを `&&` で繋がない** — `bash -e` は `A && B` の A の失敗では止まらない（&& の左は errexit の対象外）。
    docs ステップの `grep -q A && grep -q B` の 10 行は、A の側がゲートになっていなかった（v0.22 Phase 107 で見つけて
    1 行に 1 つへ分けた）。`||`（`|| true` を含む）・`!` で始まる文・`set +e` も同じくゲートを素通りさせる。
    `scripts/docs-gates.sh` は起動時に自分を調べ、コメント以外の行にこれらがあれば止まる（正規表現で書き方を 1 つずつ
    取り締まると、行の継続や引用符の中の `#` ですり抜けた。PR #114 のレビュー指摘）
- **ci.yml の `run:` に GitHub Actions の式の開始記号（`$` と `{{`）を書かない**
  - 雛形 deploy.yml の中身を grep で縛るときなどに、`${{ steps… }}` を文字列として
    書くと Actions が bash より先に評価して空文字に置き換え、照合が別物になる。
    式を含まない断片（`steps.pages.outputs.host }}`）を `grep -F` で見る
- **MSRV の検査は `RUSTUP_TOOLCHAIN` で版を指定する**（ci.yml の `msrv` ジョブ）
  - リポジトリの `rust-toolchain.toml`（stable）が rustup の既定より優先されるので、
    `dtolnay/rust-toolchain` で古い版を入れるだけでは stable で検査してしまう。
    `rustc --version` の確認も外さない
  - MSRV は 1.99（10-18 に当時の最新の stable へ上げた）。kabosu・tankan も `rust-version.workspace`
    で同じ版にする — cargo の依存の選び方はワークスペースでいちばん低い MSRV に合わせるので、
    1 つだけ低いと依存が上がらない（1.85 の kabosu・tankan のせいで、1.88 を要る globset 0.4.20・sha2 0.11.1 等が止まっていた）。
    MSRV を変えたら、README・リリースノート（release.yml）・docs も直す
- `docs/design/` は git 管理外のローカル設計ノート。公開物（コード・README・コミット）から
  参照しない

### 開発コンテナ

- 開発コンテナ内（`.devcontainer/`）は `CARGO_TARGET_DIR=/cargo-target` のため、CLI 実機確認は
  `"$CARGO_TARGET_DIR/debug/setoka"` を使う（`./target/debug/setoka` は**存在しない**）
- 環境定義は `.devcontainer/Dockerfile` が唯一で、devcontainer.json とラッパーの不変条件は
  `.devcontainer/README.md` の表を参照
