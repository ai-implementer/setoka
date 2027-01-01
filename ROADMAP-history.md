# ロードマップの記録

ROADMAP.md から移した、リリース済みの版の要約と内訳（v0.1〜v0.24）・リリースごとの利用の記録（v0.20 から）・レビュー・見直しの記録
（v0.20 Phase 93 で分けた）。**今の計画と候補は ROADMAP.md**。ここは過去の判断の根拠を引くための
記録で、後から書き換えない（レビュー・見直しの ⬜ は移した時点の状態。未着手の項目の今の状態は
ROADMAP.md の「レビューからの持ち越し（未着手）」で管理する）。マイナー版をリリースするときに、
ROADMAP.md の「現在」の節をここの「各版の内訳」の先頭へ移す（`release` スキル）。公開サイト（docs）には
出さない。

## 各版の要約

- **v0.1**（Phase 1〜6）
  - build / dev サーバ / 日本語検索 / llms.txt / tankan SSR / fmt・lint・check
- **v0.2**（Phase 7〜12）
  - 執筆表現 / 数式 / ページナビ / 検索のセクション単位化
  - デプロイ雛形 / インクリメンタルビルド
- **v0.3**（Phase 13〜18）
  - 執筆の即効改善 / ページ Markdown 配信とコピー / 用語統一 lint
  - tankan class・pie / git 連携メタ / dogfooding 改善
- **v0.4**（Phase 19〜23）
  - 表記ゆれの組み込み lint / 検索の同義語・タイポ改善
  - OpenAPI・JSON Schema SSR / flowchart スタイル構文
  - **v0.4.1**: content 同伴アセットの自動コピー
- **v0.5**（Phase 24〜29）
  - tankan スタイル構文の全図種展開 / コードブロックの opt-in 索引
  - OpenAPI Swagger 2.0・スキーマ一覧 / tankan mindmap・timeline
  - 形態素トークナイザ PoC は実測の結果見送り
  - dogfooding 改善 — 404 ページと `lint --fix`
- **v0.6**（Phase 30〜35）
  - 検索インデックスの位置情報化（フォーマット v3）/ フレーズ検索
  - ビルドのページ並列化（render・index）
  - 検索スタックのライブラリ化と OPFS キャッシュ
  - dogfooding 改善 — 近接ブースト・フレーズヒント・ビルド時間表示
- **v0.7**（Phase 36〜38）公開・配布の整備
  - [ドキュメントサイト](https://ai.implementer.net/yuzu/)を GitHub Pages へ公開
  - tag push で 4 プラットフォームのバイナリを配布する release.yml
  - [tankan の crates.io 単独公開](https://crates.io/crates/tankan)
  - 名前 `yuzu`・`yuzu-core` の取得済み判明により、本体の crates.io 公開は将来構想へ再定義
- **v0.8**（Phase 39〜41）執筆機能の拡充
  - コードブロックの表示メタ（title / 行ハイライト / 行番号。JS ゼロ維持）
  - リダイレクト・エイリアス
  - dogfooding 改善 — エイリアス診断の行番号・コードメタ lint・sitemap.xml・
    `git.lastUpdated` のサブディレクトリ運用バグ修正
- **v0.9**（Phase 42〜45）執筆機能の拡充 第 2 弾
  - コンテンツインクルード（`file=`）/ 図表番号と相互参照 / 折りたたみ（`> [!NOTE]-`）
  - dogfooding 改善 — 折りたたみの自動展開・fmt の独自記法温存・
    図表番号のサイト全体通し番号
  - **v0.9.1**: サイドバーのスクロール位置維持
- **v0.10**（Phase 46〜49）実運用の質を上げる
  - 診断の機械可読出力（`--format {human,json,github}`）
  - 検証の網羅性 — API 仕様の `file:` 参照・`yuzu.jsonc` のキー診断
  - watch・キャッシュの正しさ
  - dogfooding 改善 — 検索の追加読み込み・`yuzu fmt --diff`・scaffold 刷新・SIGPIPE 対応
  - **v0.10.1**: 外部コードレビュー指摘の修正 — 出力先の境界検証・ページ URL の検証・
    エイリアス `.` の拒否・ハイライト無効時のインクルード欠落修正・走査エラーの伝播・
    URL エスケープ・vendor 取得のバージョンとアーカイブのチェックサム固定
    - **非互換**: `output.dir` がルート外・ルート自身・`input.dir` / `public/` /
      `theme/` / `.yuzu` と重なる場合はエラー / ルートから出力先（と `.yuzu`）までの
      経路にシンボリックリンクがあればエラー / `x.md` と `x/index.md` の共存・
      エイリアス `"."`・ファイル名の URL 危険文字（`#` `?` `%` `"` 等）もエラー
- **v0.11**（Phase 50〜53）執筆機能の拡充 第 3 弾
  - タブ / コードグループ（JS ゼロ）
  - Markdown 断片のインクルード（` ```include `）
  - 用語集・略語 — 設定の辞書から `<abbr>` 化とページ自動生成
  - dogfooding 改善 — 約物に隣接した強調・定義リスト・検索結果のセクション絞り込み
    （エンジン側）・ポート衝突の案内と `build --watch` のポート指定・
    キャッシュ保存の原子化
- **v0.12**（Phase 54〜57）読む体験の完成
  - 全文検索の結果専用ページ — `?q=` / `?section=` を URL で共有。
    ドロップダウンはサジェストへ格下げ
  - 印刷・PDF 対応 — 画面 UI 非表示・常にライト配色・折りたたみとタブの全展開・thead 再掲
  - ナビと目次の規模対応 — サイドバー折りたたみ・入れ子 TOC・`theme.toc.levels`・
    scrollspy の基準線修正
  - dogfooding 改善 — サイト URL 更新
- **v0.13**（Phase 58〜61）lint の制御性
  - ページ単位の抑制（frontmatter `lintDisable`）
  - 行単位の抑制（`<!-- yuzu-lint-disable-next-line -->` コメント）
  - `lint.rules` の「ルール ID → bool」化による全ルールの enable/disable
  - dogfooding 改善 — 抑制記法を docs・scaffold で実運用・SSR 図のモバイル対応
  - Phase 外 — ビルド進捗ログ（処理中ページ・watch の変更ファイル表示）と
    comrak 整形パニックの防御（該当ページを原文へ縮退）
- **v0.14**（Phase 62〜63）設定基盤の刷新 = TOML 化
  - 依存ゼロ・`no_std + alloc` の TOML ライブラリ **kabosu** を新設（設計は
    [docs/content/development/kabosu.md](docs/content/development/kabosu.md)。
    [crates.io で単独公開](https://crates.io/crates/kabosu)）
  - 設定を `yuzu.jsonc`（JSONC）から `yuzu.toml`（snake_case キー）へ全面移行
  - **非互換**: JSONC の互換読み込み・変換コマンドは無し / 未知キー・型違い・重複キーは
    設定エラー（exit 2）で停止 / `config-unknown-key`・`config-duplicate-key` ルールは
    廃止 / `.yuzu/settings.json` は廃止 / envKey が変わるため移行後の初回ビルドは
    フルビルド
- **v0.15**（Phase 64〜67）正しさ・堅牢性
  - URL のパーセントエンコード — route → URL の変換点を 1 つに決め、非 ASCII も含めて
    本文・ナビ・llms・sitemap・検索索引で同じ表記。著者のエンコード済み参照と
    aliases はデコードして照合
  - 配信のシンボリックリンク遮断と `syntect.css` の条件出力 — テーマ上書きは
    デフォルトテーマの変更へ追随する契約を明文化
  - 外部リンク切れ検査の opt-in（`yuzu check --external-links`）— HTTP は curl へ委譲し、
    4xx だけ warning・環境要因は `summary.skipped` へ
  - dogfooding 改善 — docs の外部リンク検査を週次実行・preview のリンク遮断 e2e
  - **非互換**: `unsafe-page-path` はファイル名では `\` と制御文字だけに縮小
    （`#` `?` `%` 等を含むファイル名が受理される）/ 一方
    `markdown.glossary.page`・`search.page`・`aliases` は Windows 予約文字を全 OS で拒否 /
    非 ASCII を含む URL がパーセントエンコード形になる（本文リンクは従来どおり）/
    `highlight.enabled = false` で `syntect.css` を出力しない（`base.jinja` を
    上書きしている利用者は追随が要る）/ preview・dev がシンボリックリンクを辿らない
- **v0.16**（Phase 68〜71）kabosu の TOML 1.0 完全対応
  - 未対応だった 6 構文（float / date-time / 16,8,2 進整数 / 複数行文字列 /
    インラインテーブル / テーブルの配列）を実装
  - 公式 [toml-test](https://github.com/toml-lang/toml-test) の TOML 1.0.0 対象ケース
    （valid 205 / invalid 474）を全通過して
    [kabosu 0.2.0](https://crates.io/crates/kabosu) を公開
  - TOML 1.1 でだけ妥当な記法（`\e` / `\xHH`・インラインテーブルの改行と末尾カンマ・
    秒を省略した時刻）は `Unsupported(TomlV11)` として「1.0 には無い記法」と案内する
  - **yuzu 本体の機能追加は無し** — `yuzu.toml` に書ける構文が増えるだけ
    （インラインテーブル・テーブルの配列・日時・小数・複数行文字列が
    「未対応の構文」エラーにならなくなった）
- **v0.17**（Phase 72〜75）CLI の使い心地
  - グローバル引数 `--root <DIR>`（指定時は上方向探索をしない）と実行文脈 `Cx` の集約
  - `-q` / `-v`（`RUST_LOG` より優先。`-q` は warn を残す）と
    `search --format {human,json}`（`--json` は非表示の互換エイリアス）
  - `yuzu completions <shell>` — bash / zsh / fish / powershell / elvish の補完スクリプトを
    clap の定義から実行時に生成（同梱しない・動的補完はしない）
  - dogfooding — docs のビルド・検証を `--root docs` へ統一、scaffold の deploy.yml に
    サブディレクトリ運用の案内
  - **記法・テーマ・レンダリング結果は変えていない**（`CACHE_FORMAT_VERSION` の bump 無し）
  - Phase 外の修正 — stderr への書き込みに失敗するとビルドが途中で落ちていた
    （`yuzu build 2>&1 | head` で再現。`--force` なら `_search` が消えたまま残る）
- **v0.18**（Phase 76〜80）公開サイトの仕上げ
  - `<head>` に canonical・共有カード（OGP）・`generator`（新キー `site.image`）
  - 初めて使う人が最初に踏む不具合 6 件の修正（10-04 の見直しで発見）— Linux で
    `yuzu dev` の再ビルドが止まらない / Mermaid の入力でビルドが落ちる / frontmatter の
    読み違い（新ルール `frontmatter-unrecognized`）/ 雛形 deploy.yml の版の固定 /
    MSRV の検査（ワークスペースは 1.87 へ）/ `base_url` での panic と panic 時の終了コード
  - 見出しのパーマリンクをキーボードと支援技術から届く形に・読了時間と文字数
    （`theme.reading_time` / frontmatter `readingTime`）
  - OS ダーク追従 — JS 無効でも切替ボタンなしでも OS の設定に従う。`theme.dark` を
    `"toggle"` / `"auto"` / `"light"` の 3 値に（旧形式の bool も読む）
  - dogfooding — 読了時間を本文の前へ・雛形 deploy.yml でも共有カードが出る・
    docs サイトの og:image
  - **v0.18.1**: 同梱 mermaid（11.17.2）・KaTeX（0.18.11）の脆弱性勧告への対応と、
    黙って誤った結果を出す不具合 4 件の修正 — サイト通し番号の本文キャッシュ・
    隠しディレクトリ配下での監視・通常 build の `build_id`・外部リンク検査の `.curlrc`
  - `CACHE_FORMAT_VERSION` 22 → 23（Phase 78 の 1 回）
- **v0.19**（Phase 81〜86）配布物と第一印象
  - 第三者のライセンス表記 — リリースのアーカイブ（cargo-about）・利用者のサイトの dist
    （mermaid・KaTeX と検索の wasm・分かち書きのモデル）・crates.io の 3 crate
  - 脆弱性の窓口（SECURITY.md・private vulnerability reporting）と依存の監視（dependabot・
    cargo-deny・同梱の vendor 資産の勧告の定期照合）
  - 公開範囲の制御 — 原稿の `.md` の配信を止める設定（`llms.page_md` / frontmatter `pageMd`）・
    dev / preview の Host / Origin の検査（`dev.allowed_hosts`）・docs「社内で公開する」
  - docs と雛形を実際の動作に合わせる — 設定例の TOML 化・雛形 deploy.yml はリリースの
    アーカイブを SHA256SUMS で照合して使う・用語集は同じ階層の末尾・CLI のヘルプの日本語化・
    FAQ と目次の見直し・docs サイトはタグで公開
  - build が壊れたページを黙って出さない — リンク切れ・取り込みの失敗の件数を最後に 1 行で・
    原稿 0 件の警告・ログの時刻と色・大文字小文字を区別しない FS の孤児掃除・
    `route-case-conflict`・`check --no-fmt`・原稿の書き込みを一時ファイル経由に
  - dogfooding — 利用者のサイトに出るライセンス表記の docs・dev / preview がテキストファイルに
    `charset=utf-8` を付ける
  - **非互換**: `base_url` / `--base-url` の `.` で始まる値は設定エラー / `yuzu check` の画像の
    判定が build のコピー対象に揃って厳しくなる（隠しファイル・`input.ignore` の対象・
    シンボリックリンク・大文字小文字だけが違う参照）/ 用語集が同じ階層の末尾に並ぶ /
    ログの時刻は `dev`・`build --watch` だけ・パイプ先に色を付けない・キャッシュの内訳は `-v`
    だけ / docs サイトはリリースのタグで公開
  - `CACHE_FORMAT_VERSION` 23 → 24（Phase 83 の 1 回）
  - **v0.19.1**: 同じ判断が 2〜3 か所に別々に書かれていたことから出ていた不具合 3 件の修正
    （10-12 レビューの R1〜R3）— dist に出すもの（掃除で残る syntect.css・build_id、check の
    `/404.html`・`/llms-full.txt` の判定）・build と check の診断（build で `lintDisable` が
    効かない）・設定値と引数の入口検証。**非互換**: `dev.host` / `--host` のホスト名・
    `theme.toc.levels` の不正値・`search.page` / `markdown.glossary.page` の `..` 等は設定エラー /
    `--watch` なしの `build --port` / `--host` は使い方エラー / llms を止めたサイトの
    `/llms-full.txt` へのリンクは broken-link
- **v0.20**（Phase 87〜93）最初の利用者が当たる所を直し、検証の穴を埋める
  - Windows・macOS のテストを CI に足した — CRLF の原稿で `fmt` / `check` が整形差分を出さない・
    `fmt` は改行コードを保つ・Windows の診断のパスを `/` 区切りに
  - frontmatter の YAML のパーサを saphyr（YAML 1.2）に置き換え、書き間違いを日本語・ファイル上の
    行と列・全ページ分で出す
  - 検索の順位 — タイトル・見出しにクエリの語が入っている節を優遇・同義語を 1 語として数える・
    frontmatter `search: false`・watch 中の辞書の変更の反映・検索 wasm から絶対パスを外した
  - 読者側の UI と見た目 — `site.favicon`・`site.footer`・`[[site.header_links]]`・
    `public/favicon.ico` の自動・配色の切替を OS・ライト・ダークの 3 状態に
  - 既存の原稿から始める人・他のツールから来た人へ — content の外を指すリンクの warning
    `link-outside-content`・build の最後の要約の行・トップページ / 上書き / 0 件の警告・用語集の
    記号のエスケープ・docs「他のツールとの違い」と雛形 deploy.yml の全文・PR 検証の例
  - fuzz の定期実行（kabosu・mikan・tankan）と、見つかった mikan のシャードの読み込み（桁あふれ・
    巨大な確保）・tankan の state 図と行頭の空白の panic の修正
  - dogfooding と整理 — テンプレートの文脈と URL の分類を 1 か所に・`CACHE_FORMAT_VERSION` の
    上げ忘れを検出するテスト・文書の参照先の照合・scripts の Bash 3.2 互換の検査・
    ROADMAP-history.md への分割
  - 依存 — MSRV 1.99・comrak 0.59・saphyr 0.3.3・tokio 1.54.1（RUSTSEC-2026-0386）・
    mermaid が束ねる DOMPurify の勧告 3 件は理由を書いて除外・axum の使わない features を外した
  - **非互換**: frontmatter の YAML 1.2 化（`title:<タブ>x` は構文エラー・`aliases: [a, ~]` は型の
    エラー・最後のキーのブロックスカラーに末尾の改行が付く・中身の無いブロックスカラーは空）/
    content の外を指す相対リンクは書いたまま残す（warning）/ 記号を含む用語集の用語の見出しの
    アンカーが変わる（`#init` → `#__init__`）/ `search.page`・`markdown.glossary.page` の `"/"`・`\` は
    設定エラー / テーマのテンプレート・CSS・JS を上書きしている場合は差分の取り込みが要る /
    ソースからのインストールに Rust 1.99 以降が要る
  - `CACHE_FORMAT_VERSION` 24 → 33
- **v0.21**（Phase 94〜99）外部への露出（名前を yuzu から setoka へ）
  - 名前を setoka（せとか）へ変えた — crate 名・バイナリ名・`setoka.toml`・`.setoka/`・環境変数・
    Release のアーカイブ名・docs の URL（`/setoka/`）・リポジトリ名。利用者がユーザだけなので、旧名の
    互換の読み込みや旧 URL の転送は作らない。共有カードの画像も描き直した
  - docs に「互換性と更新」— 0.x の約束（パッチ版では設定キー・コマンドとフラグ・`--format json` の
    キー・診断ルールの名前を消さない・改名しない。JSON のキーはマイナー版でも消さない）と新しい版に
    上げる手順。CHANGELOG は置かない
  - インストールに cargo-binstall（`--git … setoka-cli@=X.Y.Z`。リリースのアーカイブだけを取る）・
    SHA256SUMS の照合・macOS の Gatekeeper の手順を足した。`setoka new` の雛形を最初の 5 分の案内と
    「記法の例」に分けた
  - 問い合わせの受け口 — CONTRIBUTING・issue のテンプレート。PR は受け付けない（作成を collaborator に
    制限）
  - docs に「mdBook との比較」、README の冒頭に想定する利用者と英語の 2 行
  - 利用の記録の表と、リリースの 14 日後に記録する手順
  - **非互換**: 名前の変更（バイナリ `setoka`・設定ファイル `setoka.toml`（`yuzu.toml` は読まない）・
    `.setoka/`・deploy.yml の `SETOKA_VERSION` とアーカイブ名・テーマの保存キー・検索 wasm の公開クラス
    `MikanSearch`）/ docs の URL が `/setoka/`（`/yuzu/` は 404）
  - `CACHE_FORMAT_VERSION` 33 → 34
- **v0.22**（Phase 100〜107）単独で使える機能を crate に切り出し、検証の穴を埋める
  - ブラウザ側のスモークテスト（Playwright。`tests/browser/`・CI の browser ジョブ）と、`build --watch`・`dev`・`preview`
    の結合テスト（setoka-cli の `tests/`。Windows・macOS でも動く）を足した
  - 単独で使える 5 つの機能を crate に切り出し、crates.io へ公開した（どれも 0.1.0）— shikuwasa（YAML の安全な読み込み）・
    amanatsu（OpenAPI / JSON Schema の静的 HTML 化）・hebesu（日本語の表記ゆれの検査）・jabara（開発サーバ。
    setoka-server を改名）・kunenbo（出力先への安全な書き込み）。setoka の出力は v0.21.0 と同じ（docs と雛形のサイトの
    dist をバイト単位で比べた）
  - 出力先と原稿への書き込みを、clippy の `disallowed-methods` で kunenbo と `rewrite_source` の口に縛った
    （10-12 レビューの R8）
  - docs のゲートを `scripts/docs-gates.sh` にまとめ、ci.yml と verify スキルから呼ぶ（10-07 見直しの F6）。`&&` で
    繋いでいて検査になっていなかったゲート 10 行を直した。docs の `setoka.toml` の引用の範囲は setoka-cli の結合テストで
    照合する
  - 依存 — saphyr 0.3.4・notify 8.2.2・rust-embed 8.14.0 など（PR #90）
  - **非互換**: `RUST_LOG` で配信と監視のログを絞るときの名前が `setoka_server` から `jabara` に / `public/` に
    `.kunenbo-tmp-{数字}` の名前があると build がエラー / ログの文言（build の API 仕様の警告に `page=` が付く・check で
    `$ref` 先を読めないときの WARN の行が出ない）
  - `CACHE_FORMAT_VERSION` は 34 のまま・MSRV は 1.99 のまま
- **v0.23**（Phase 108〜115）依存の追随とコードの整理
  - 本文の組み立て（`render_body_html`）の記法ごとの組み替えを各記法のモジュールへ移し、合成ページに原稿が無いことを型
    （`PageOrigin`）で表した。小さい整理（`rel_to_slash`・`SourceHash`・`BuildFlags`・tankan の前置き行と SVG のルート要素の
    共通化）。この 3 つの Phase で出力は変わらない
  - 依存の major 更新 — comrak 1.2.0（1.3 以降は整形の不具合で止めた）・minijinja 3・saphyr 0.4・notify 9・vaporetto 0.7
    （分かち書きは変わらない）・wasm-bindgen 0.2.130・mermaid 12.4.1（11 の見た目を保つ設定）・KaTeX 0.19.1。範囲内の依存も
    上げ、検索 wasm を作り直した
  - `setoka fmt` は整形を変わらなくなるまで繰り返す（上限 4 回。変わり続ければ原稿のまま）。`search.dictionary` に旧形式の
    モデルを指定すると、変換の手順を示すエラーになる
  - 汎用ライブラリの版を上げた — shikuwasa・amanatsu・jabara 0.2.0・mikan 0.4.0・tankan 0.2.3（crates.io への公開は非同期。12-13 に公開した）
  - **非互換**: frontmatter と API 仕様の YAML の読み方（saphyr 0.4。今までエラーだった書き方が読める）/ 数式が有効なとき
    `setoka fmt` が地の文の `$` を `\$` に書き換える / comrak 1.x の仕様の変化（記号だけの見出しの id・同じ脚注の重複・
    `>[!NOTE]`・表の `\\|`・自動リンク・インライン数式の改行）/ Unicode 18 の文字を含む見出しの id / `theme/` で上書きした
    テンプレートで minijinja 3 の書き方の結果が変わる / mermaid 12（Safari 17.4 以降・mindmap の配置・大きさ）/
    `search.dictionary` の 0.6 の形式のモデルは読めない
  - `CACHE_FORMAT_VERSION` 34 → 37・MSRV は 1.99 のまま
- **v0.24**（Phase 116〜121）執筆の時の検査を広げ、性能を測る
  - `setoka check` の新しい診断 — client 描画の Mermaid の書き間違い（`mermaid-syntax`）・API 仕様の文書の中の指す先の無い `$ref` と
    循環（`spec-error`）・クエリ付きの同じページへのリンク
  - `setoka lint --fix` と `setoka fmt` が原稿を壊す不具合を直した — 直した後・整形した後を前と比べ、リンク・強調・表のセル・
    抑制の対象などが変わるなら書き換えない。整形のコーパステストを足した
  - 外部ファイルを参照するページの本文もキャッシュし（docs の変更なしのビルドが 250 → 31 ms）、`-v` で段階ごとの時間を出す
  - 表記ゆれの検査を単独のコマンド `hebesu`（crate hebesu-cli）にした
  - 検索の通知に分かち書きのモデルの著作権表示を足し、範囲内の依存を上げ、検索 wasm を作り直した。comrak は 1.2.0 のまま（1.5.0 の
    整形も日本語の原稿を壊す）
  - 汎用ライブラリの版を上げた — tankan 0.2.4・amanatsu 0.3.0・mikan 0.4.1・kunenbo 0.1.1・hebesu-cli 0.1.0（crates.io への公開は非同期。
    2027-01-01 に公開した）
  - **非互換**: 上の診断が既存の原稿で見つかると `setoka check` が終了コード 1 になる / 整形や修正で意味が変わるページ・箇所は
    書き換えずに警告や報告だけにする / `setoka lint` が URL をそのまま文言にしたリンクの中などを検査しない / 読み取り専用の
    原稿は書き換えずにエラーにする
  - `CACHE_FORMAT_VERSION` 37 → 39・MSRV は 1.99 のまま

検索エンジン本体 **mikan**（旧 yuzu-index-format）と wasm ラッパ **mikan-wasm**
（旧 yuzu-search-wasm）は v0.7 リリース後に yuzu- プレフィックスを外して改名し、
mikan は crates.io で単独公開している（tankan と同じく独立バージョン）。

各版の Phase 内訳:

## 利用の記録

**11-17 にユーザが当面記録しないと決めた**（利用者がユーザだけで、個人で使うため）。表と数え方は、記録を
再開するときのために残す。

リリースの 14 日後に、その版の利用の数を 1 行ずつ足す（v0.21 Phase 99 で始め、v0.20.0 から記録する。手順は `release` スキルの
「5. リリースの 14 日後に利用の数を記録する」）。数は、この表を足した後も書き換えない。

- ダウンロード — 各アーカイブのダウンロード数の合計から、release.yml が SHA256SUMS を作るために取った
  分（アーカイブごとに 1 回）を引いた数。SHA256SUMS は数えない。自分の確認で取った分は、分かれば引き、
  分からなければ行に注記する
- 閲覧 — GitHub の traffic の直近 14 日の閲覧数と閲覧者数（測った日で値が変わるので、測った日を書く）
- star・issue — 測った日の star の数と、リリースから測った日までに作られた issue の数
- 不具合 — リリースから測った日までに見つかった、その版の不具合の数（bug ラベルの issue と、自分で
  見つけて直したもの）

| 版 | リリース | 測った日 | ダウンロード | 閲覧（回 / 人） | star | issue | 不具合 |
| --- | --- | --- | --- | --- | --- | --- | --- |

## 各版の内訳

<details>
<summary>完了済み: v0.24（Phase 116〜121）の内訳</summary>

テーマは「**執筆の時の検査を広げ、性能を測る**」（6 つの Phase）。12-13 に策定し、12-27 にユーザが範囲を確定した。リリース判定の確認は
2027-01-01（main 67d704c）に行った: v0.23.0 との dist の差分は、docs・雛形とも検索 wasm・`search.js`（コメントだけ）・検索の
ライセンスの通知の 3 ファイルだけ。新しい診断の誤検出は docs・雛形とも 0 件。`cargo update --dry-run` に Phase 121 の後で出た
5 件（thiserror・thiserror-impl・smallvec・syn・adler32furious のパッチ版）が残るが、公開直後で、上げると検索 wasm の作り直しが
要るので、上げずにリリースすると決めた（ユーザが確定）。ほかの判定はすべて満たした。以下は計画と各 Phase の記録を、「現在」の節から
そのまま移したもの（「解除の条件」は今も使うので ROADMAP.md にも残した）。

**v0.23.0 まで公開済み**。crates.io で公開済みなのは kabosu 0.2.1 / tankan 0.2.3 / mikan 0.4.0 / shikuwasa・amanatsu・jabara 0.2.0 /
hebesu・kunenbo 0.1.0（setoka のリリースとは非同期。手順は `publish-crate` スキル。v0.23 で版を上げた 5 つは 12-13 に公開した）。
v0.23 の計画と各 Phase の記録は ROADMAP-history.md の「完了済み: v0.23（Phase 108〜115）の内訳」。

次は **v0.24**（テーマ「**執筆の時の検査を広げ、性能を測る**」）を 6 つの Phase で進める。12-13 に策定した。v0.23 で v0.24 の
候補に回した 5 つ（Mermaid の書き間違いの check・hebesu の単独のコマンド・性能（E5）・Windows のシェルの e2e・walkdir 3）と、
v0.23 の作業で残った点（モデルの著作権表示・`cargo doc` の警告など）から選んだ。

- **範囲**（12-27 にユーザが確定）: v0.24 に入れるのは「執筆の時の検査」と「性能」の 2 つのまとまり。「検証の穴」（Windows の
  シェルの e2e・CI の穴・長い関数）と「依存」（walkdir 3）は v0.25 の候補に移す。v0.23 で残った点は、まとまりに依らず入れる
  （ライセンスの表記の不足を含むため）

### v0.24 の方針

- **目的**: 書いているときに気付ける誤りを増やす（client 描画の Mermaid・API 仕様の参照・表記ゆれを単独で）。あわせて、
  今の性能を測って記録し、測った結果で目立つ所だけを直す
- **既存との互換は気にせずに直す**（12-27 にユーザが確認。利用者はユーザだけで、本格的にはまだ使っていない）。設定・コマンド・
  出力・公開 crate の API を、互換のために残したり旧名を受け付けたりしない。直したほうがよい所はその Phase で直す。
  `docs/content/reference/compatibility.md` の約束と食い違う変更をするときは、同じ PR でそのページも直す。変えた内容の記録
  （リリースノート）と、誤った原稿・設定を知らせるエラーの文言は今までどおり書く
- **Phase は 1 つずつ外せるようにする**（どれかを v0.25 に回しても、ほかの Phase が成り立つ）。mikan を変える作業は最後の
  Phase にまとめ、検索 wasm の作り直しを 1 回にする
- **新しい診断は `setoka check` を赤くしうる**（既存の原稿で新しく見つかる誤り）。非互換と注意に書き、docs と雛形の原稿で
  誤検出が無いことを確かめる。`setoka lint` が評価しない診断は `rules::CHECK_ONLY` に足す

### Phase の順序と理由

| Phase | 中身 | 出力 | 判断点（着手時） |
| --- | --- | --- | --- |
| 116 性能 | 段階ごとの時間を測る・インクルードのあるページの本文もキャッシュする・E5 | 変えない | 時間の出し方・キャッシュの判定 |
| 117 Mermaid の書き間違いの check | まず誤検出の率を測る。低ければ check の新しい診断にする | 診断が増える | 診断の名前と既定・誤検出が多いときの扱い |
| 118 API 仕様の文書の中の参照 | 指す先の無い `$ref`・循環を check で報告する（amanatsu 0.3.0） | 診断が増える | 深刻度・循環を誤りにするか |
| 119 hebesu の単独のコマンド | 表記ゆれを setoka 無しで検査する CLI | 変えない | crate の分け方・Markdown を読むか |
| 120 検証の小さい穴 | 整形の冪等のコーパステスト・script の実行権限の検査・開発コンテナの道具 | 変えない | コーパスの作り方 |
| 121 mikan と依存の追随（最後） | モデルの著作権表示・ワークスペース全体の `cargo doc`・`cargo update`・検索 wasm の作り直し（1 回） | 通知と wasm | mikan の版 |

- 出力を変えない 116 を先にし、診断を増やす 117・118 をその後にする。119・120 はほかと独立
- 121 は最後にする（mikan の変更と `cargo update` をまとめて、検索 wasm を 1 回で作り直す。Unicode のデータを持つ依存が
  上がったら `CACHE_FORMAT_VERSION` を上げる）

### 入れないもの（v0.25 の候補）

- 検証の穴: ci.yml のシェルの e2e を Windows でも動かす・CI の穴・長い関数（12-27 に v0.25 へ回すと確定）
- 依存: walkdir 3 系への更新（12-27 に v0.25 へ回すと確定。下の「今後の候補」）
- 検索の OPFS に古いモデルが残る件（PR #144 のレビューの参考の指摘）: 古い検索 wasm の移行は考えない（12-13 にユーザが決めた）
- comrak 1.3 以降への更新: 上流の整形が直るまで 1.2.0 のまま（下の「解除の条件」）。上流への報告はしない（12-13 にユーザが決めた）

### 解除の条件（v0.23 から持ち越した固定と除外）

- **comrak の `=1.2.0`**: 上流の新しい版で、Phase 120 の整形のコーパステスト（冪等と HTML の同一）と、setoka-core の
  `format_test` の日本語の強調・脚注のラベル・複数行の数式・情報文字列のテストが通ったら上げる
  - 12-31 に確かめた結果（121）: 1.5.0（12-28）も満たしていない。日本語の強調の前後の文字を数値文字参照に変える。Phase 120 で
    「壊れる整形はせずに原稿のまま返す」ようにしたため、日本語の強調のテストが 1.5.0 でも通ってしまっていたので、整形を見送ったら
    落ちるように直した
- **DOMPurify の勧告 2 件の除外**（`scripts/vendor-advisories.sh`）: mermaid が DOMPurify 3.4.18 以降を中に入れた版を出したら
  mermaid を上げて外す。**deps.yml の週次の実行では気付けない**（今同梱している版を勧告と照合するだけで、mermaid の新しい版は
  見ない）ので、121 で手で確かめる: `npm view mermaid versions` で新しい版を見て、その版の tarball の
  `dist/mermaid.min.js.map` の `sources` から `dompurify@` の版を読む（無ければ `dist/mermaid.min.js` を調べる）。`package.json` の
  範囲（`^3.4.17` など）では、中に入っている版は分からない
  - 12-30 に確かめた結果: 12 系の最新は 12.4.1 のまま（DOMPurify 3.4.17）で、条件は満たしていない。13.0.0（12-16）は DOMPurify を
    含まないが、全体を書き直した版で source map も無い。上げるかは別に決める（下の「今後の候補」の「mermaid 13 系への更新」）
- **es-toolkit と js-yaml の勧告の除外**（同じスクリプト。12-30 の PR #153 と 12-31 の PR #159）: mermaid が es-toolkit 1.53.1 以降・
  js-yaml 4.3.3 以降を中に入れた版を出したら上げて外す。確かめ方は DOMPurify と同じ（121）。es-toolkit は問題の関数が入って
  いないので影響しないが、js-yaml は細工した図で起きる（起こせるのは信頼する前提の書き手だけなので受け入れている）

### リリース判定

- 116〜121 が ✅（外した Phase は、理由を書いて v0.25 の候補に移す）
- 新しい診断（117・118）が docs と雛形の原稿で誤検出しない。`setoka check` の終了コードが docs と雛形で 0 のまま
- v0.23.0 の setoka と今の setoka で docs と雛形のサイトの dist を比べ、差分がすべて意図した変化で、理由を記録している
  （116・119・120 は差分が無い）
- 性能の計測の結果（116）を記録している
- ブラウザのテスト・test-cross（Windows・macOS）・docs ゲート・`docs_excerpt` が通る
- `cargo update --dry-run` で更新が無く、dependabot の開いた PR が無く、cargo-deny と deps.yml が通る
- 仮決めのままの判断点が無い
- crates.io への公開は判定に入れない（非同期）

### 非互換と注意に書く見込みのもの

- `setoka check` に新しい診断が増える（117 の Mermaid の書き間違い・118 の API 仕様の参照）。既存の原稿で見つかると
  終了コード 1 になる（抑制の書き方は今までの診断と同じ）
- 本文のキャッシュの形式を変えれば（116）、最初のビルドが全ページを作り直す
- amanatsu 0.3.0 は `check` の結果が増える（118）
- 整形すると表示が変わるページは `setoka fmt` が書き換えず、警告を出す（120）

### ユーザの作業

| 作業 | Phase | 時期 |
| --- | --- | --- |
| 計画の PR で内容を確かめる | — | 計画の PR のレビュー |
| 各 Phase の判断点を決める | 116〜121 | 着手時 |
| publish（tankan 0.2.4・amanatsu 0.3.0・kunenbo 0.1.1 → hebesu-cli 0.1.0・mikan 0.4.1 など） | 117・118・119・121 | それぞれのマージ後 |

### 現状の確認（12-13。main 4b84b1f）

- **性能**（開発コンテナ。Linux aarch64・12 コア・release ビルド）:
  - docs（27 ページ）: 全部の作り直し 0.66〜0.87 秒・2 回目以降 0.47〜0.53 秒。2 回目以降でも 5 ページは本文のキャッシュを
    使わない（`body_misses=5`。インクルードや API 仕様を参照するページ）。`build --watch` の 1 回分では、ページの描画が
    約 210 ms で、ほぼすべてが `guide/code-and-math.md`（インクルードがあり毎回作り直す）。検索の索引は約 50 ms
  - 500 ページの試験用のプロジェクト（1 ページに見出し 3・コード・表・本文 20 文）: 全部の作り直し 0.32 秒・2 回目以降
    0.10〜0.18 秒・1 ページを変えて 0.14〜0.15 秒
  - E5（静的ファイルの読み直し・原稿の sha256 の重複計算）は、この規模ではミリ秒の差
- **Mermaid**: tankan は書き間違い（`Error::Parse`）と未対応（`UnsupportedDiagram` / `UnsupportedSyntax`）を分けて返す。
  client 描画の図は今は build も check も何も言わない
- **API 仕様**: 別ファイルへの `$ref` の読み込みとパースまでを check し、文書の中の参照（`#/components/schemas/Nope`）の
  指す先の有無と循環は見ない（描画で注記になるだけ）
- **hebesu**: ライブラリだけ（依存ゼロ。CI が package の manifest で縛る）。Markdown を読むには comrak が要る
- **v0.23 で残った点**:
  - 分かち書きのモデルの著作権表示: 同梱の `LICENSE-MIT` は許諾文だけで、著作権者（LegalForce, Inc.・LegalOn Technologies, Inc.）は
    取得の script が写していない `LICENSE` にしかない。dist の `_search/THIRD-PARTY-LICENSES.txt` と mikan の crate に入っていない
    （MIT は著作権表示を含めることを求める）
  - `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --keep-going` が 5 つの crate の 15 件で落ちる（12-30 に数え直した。
    `--keep-going` を付けないと最初に落ちた crate で止まり、残りが見えない）。CI では検査していない
    - 非公開の項目へのリンク 11 件: setoka-core 5・mikan 4・setoka-render 2
    - 閉じていない HTML タグ 2 件: mikan-wasm（`<docId>`・`<mark>` をバッククォートで囲んでいない）
    - リンクになっていない URL 2 件: setoka-cli
  - 整形の冪等を確かめるテストは、書いた例の数件だけ（v0.23 Phase 111 のレビューでは約 2 万件の入力で確かめられた）
  - script の実行権限が外れても、その script を CI が実行するまで気付けない（v0.23 Phase 115）
  - 開発コンテナに wasm-bindgen-cli（0.2.130 は musl 版が要る）・binaryen・C++ のコンパイラ（fuzz）が無い

### 116 性能 ✅

**概要**: build と watch の段階ごとの時間を測れるようにし、今の値を記録する。測った結果でいちばん大きい所（インクルードの
あるページの本文を毎回作り直す）を直し、E5 は小さい整理として片付ける。出力は変えない。

- 現状: 上の「現状の確認」の性能
- やること
  - `-v` のログに段階ごとの時間（設定と原稿の読み込み・ページの描画・静的ファイル・検索の索引・llms）を出す
  - インクルード（`file=`）と API 仕様のファイルを参照するページの本文も、参照先の中身のハッシュでキャッシュする（検索 tf の
    `search_deps_sha256` と同じ考え方。参照先のハッシュを `source_sha256` に畳み込まない = CLAUDE.md の注意）
  - E5: 原稿の sha256 を 1 ページ 1 回にする（`SourceHash` を渡す）。静的ファイルの読み直しを減らす
  - docs・雛形・500 ページのプロジェクトで、全部の作り直し・2 回目以降・1 ページの変更・dev の 1 回の再ビルドの時間を測り、
    ROADMAP と docs「ビルドの仕組み」に記録する（10-07 見直しの F5 の一部）
- 完了条件: 次のどの場合も、通常の再ビルドの出力が `--force` の出力とバイト単位で同じことを結合テストで確かめる
  - 参照先だけを変えた: コード引用の `file=`・`include` のフェンス・API 仕様の `file:`・仕様の文書の中の外部ファイルへの `$ref`
    （参照先がさらに別のファイルを参照する場合を含む）
  - 原稿に直に書いた API 仕様から外部ファイルを参照し、そのファイルだけを変えた
  - 参照先を消した・消したファイルを戻した（読めなかったことも依存として記録する。記録しないと、戻しても注記のままになる）
  - 参照が無くなった・参照先の数が変わった
- 判断点（12-30 にユーザが確定）
  - 時間の出し方: `-v` のログに出す（新しいフラグは足さない）
  - キャッシュの判定: 描画中に読んだファイルのパスと中身のハッシュを記録し、次のビルドで読み直して比べる。読めない参照が
    あるページと、外部ファイルを読んで警告が出たページはキャッシュしない（「消した・戻した」を特別に記録しなくて済み、
    警告も毎回出る）
- 結果（12-30。release ビルド・コマンドの開始から終了まで・v0.23.0 との比較。値は中央値）

  | プロジェクト | 全部の作り直し | 変更なし | 1 ページの変更 |
  | --- | --- | --- | --- |
  | docs（27 ページ） | 429 → 299 ms（ばらつきが大きく、差とは言えない） | 250 → 31 ms | 386 → 87 ms |
  | 雛形 | 124 → 128 ms | 45 → 9 ms | 102 → 66 ms |
  | 試験用（501 ページ） | 247 → 259 ms | 89 → 91 ms | 142 → 142 ms |

  - `build --watch` の 1 回分（docs）: 1 ページの変更 60〜130 ms。いちばん重い `guide/code-and-math.md` を変えたときだけ
    約 340 ms（このページの描画が 310 ms）
  - v0.23.0 と dist がバイト単位で同じ（docs・雛形・試験用）
  - PR #154 のレビューで、外部ファイルを読むページのリンク切れの警告が 2 回目の build から消える回帰が見つかり、同じ PR で直した
    （警告が出たかをリンクの書き換えとハイライトでも記録する）
  - E5: 原稿の sha256 は 1 ページ 1 回にした（`Page::source_hash`）。静的ファイルの読み直しは直さない = テーマの資産・
    同伴アセット・`public/` の処理は合わせて 3〜4 ms で、省くには更新時刻などの記録が要り、見合わない
- 非互換と注意: 本文のキャッシュの形式を変えれば `CACHE_FORMAT_VERSION` を上げる
- 工数: 中

### 117 Mermaid の書き間違いの check ✅

**概要**: client 描画の Mermaid の図を tankan で読み、書き間違い（`Error::Parse`）を `setoka check` の診断にする。tankan が
未対応の書き方は報告しない。最初に誤検出の率を測り、高ければこの Phase を v0.25 の候補に戻す。

- 現状: 下の「今後の候補」の「client 描画の Mermaid の書き間違いを check で報告する」
- やること
  - 誤検出の率を測る: mermaid 12 が受け付ける図（mermaid の docs の例・雛形・docs の図）を、tankan の `render_svg` に通し、
    `Error::Parse` になる割合を数える（ブラウザで mermaid の `parse` が通ることも確かめる。Playwright が使える）
  - 低ければ: setoka-render 側で client 描画の図を tankan に通し、`Error::Parse` を warning の診断にする（抑制できる）。
    `rules::CHECK_ONLY` に足し、docs「診断ルール」に載せる
  - 高ければ: 誤検出した書き方を tankan の未対応（`UnsupportedSyntax`）に分けるか、この Phase を外す
- 判断点（12-30 にユーザが確定）: tankan の判定を直してから check に入れる。診断は `mermaid-syntax`（warning・既定で有効・抑制できる）。
  誤検出が 3% を超えたら外す
- 計測の結果（12-30。mermaid 12.4.1 のリポジトリの docs・例・デモ・テストと setoka の図のうち、同梱の `mermaid.min.js` の
  `parse` が受け付けた 3,295 件。開発コンテナでブラウザが動かず、jsdom で実行した）

  | | 直す前 | 直した後 |
  | --- | --- | --- |
  | 誤検出（全部の出典 3,295 件） | 315 件（9.6%） | 15 件（0.5%） |
  | 誤検出（テストを除く出典 495 件） | 49 件（9.9%） | 0 件 |
  | 書き間違いの検出（正しい図の 1 行を機械的に壊し、mermaid が拒否した 479 件） | 377 件（79%） | 374 件（78%） |

  - 直した後の値は、直すときに見た図で測ったもの。知らない書き方の図では、もう少し高くなりうる
  - mindmap・timeline・packet の書き間違いは見つけられない（tankan が寛容に読むため）
- 結果: 分け直しは `crates/tankan/src/common/unsupported.rs` の 1 か所（パースに失敗した後だけ通るので、描ける図の SVG は変わらない）。
  SSR の図でも、正しい図に出ていた構文エラーの警告が出なくなる。client・ssr のどちらでも検査する。tankan は 0.2.4
  - PR #156 のレビューで直したこと: コメントの中の引用符で判定が変わる・取り込んだ Markdown 断片の中の図を見ない・Mermaid を
    無効にすると残った抑制が未使用と報告される・空の図にコメントがあると誤警告になる
- 非互換と注意: 既存の原稿で書き間違いが見つかると check が終了コード 1 になる
- 工数: 中

### 118 API 仕様の文書の中の参照 ✅

**概要**: OpenAPI / JSON Schema の文書の中の `$ref`（`#/components/schemas/…`）が指す先が無いことと、循環を、amanatsu の
`check` と `setoka check` で報告する。

- 現状: 下の「今後の候補」の「API 仕様の検査で文書の中の参照も見る」。今は描画で注記になるだけ
- やること: amanatsu の `check` に参照の解決を足し、`spec-error` / `spec-warning` の診断にする（setoka-render の
  `speccheck.rs`）。参照ファイルの上限に読めなかったファイルを数えるかも決める。amanatsu を 0.3.0 にする
  - 取り込んだ Markdown 断片（` ```include `）の中の API 仕様も検査する（今は原稿だけを見る。Phase 117 の PR #156 のレビューで
    Mermaid の同じ漏れが見つかり、こちらにもあると分かった）
- 判断点（12-30 にユーザが確定）: 指す先の無い参照は error（`spec-error`）/ 循環は、`$ref` だけをたどって定義に行き着かないものだけを
  error にする（再帰の定義は報告しない）
- 結果
  - 検査は `crates/amanatsu/src/refs.rs`。`spec-error` は抑制できないので、仕様で参照を書ける場所（表で持つ）から届く所だけを見る。
    例や既定値・`x-` の拡張・知らないキーの中はデータで、`$anchor`・途中に `$id` のあるスキーマの中・リモートも報告しない
    （`$id` の中の別ファイルは、描画のためには読む。相対の `$id` を基準にした解決には対応していない）
  - 公開されている仕様で測った: GitHub・Stripe・Kubernetes・Slack の API と JSON Schema など 9 つ・約 2.6 万の `$ref` で誤検出 0 件。
    参照をすべて壊すと、`x-` の拡張の中を除いてすべて見つける。描画の HTML は変わらない（12 の仕様で比較）
  - PR #158 のレビューで直したこと: パーセントエンコードを先に戻す・途中の `$id` を循環としない・データの中の `$ref` のファイルを
    読まない・Swagger 2.0 の `examples` をデータとして扱う・長い一本道の参照の計算量・
    OpenAPI 3.2 で増えた場所（`mediaTypes`・`itemEncoding` など）
  - パーセントエンコードした参照（`#/…/%E4%BD%8F%E6%89%80`）を描画でも解決するようにした（今までは「未解決の参照」の注記。
    `CACHE_FORMAT_VERSION` 39）
  - 基準のディレクトリの外を指す `$ref`（`../outside.yaml`）も報告する（今までは check が見落としていた）
  - 断片の中のフェンスを集める処理は setoka-core の `collect_rendered_fences` にまとめ、Mermaid の検査と共有する
  - 参照先のファイルの上限（16）は、読めなかったファイルを数えないまま
- 非互換と注意: 既存の API 仕様で見つかると check が終了コード 1 になる / amanatsu 0.3.0 の `check` の結果が増える
- 工数: 中

### 119 hebesu の単独のコマンド ✅

**概要**: 日本語の表記ゆれの検査（hebesu）を、setoka を使わずに原稿やテキストへ実行できる CLI にする。

- 現状: 下の「今後の候補」の「hebesu を単独のコマンドとして出す」。hebesu は依存ゼロのライブラリ
- やること: 判断点で決めた形の CLI を作る（報告・自動の修正・用語辞書の設定ファイル・終了コード）。README と docs
- 判断点（12-31 にユーザが確定）: 別の crate（hebesu-cli。コマンドの名前は hebesu）にする / Markdown も読む / 用語辞書は
  `hebesu.toml`（`setoka.toml` の `[lint.terms]` と同じ書き方）
- 選ぶ前の案: crate の分け方（hebesu に依存の無い bin を足して素のテキストだけを読む / 別の crate（例: hebesu-cli）にして comrak で
  Markdown を読み、コードブロックと URL を除く）/ 用語辞書の書き方 / 版（hebesu 0.2.0 など）
  - 別の crate にすると、公開する crate の一覧（docs「開発者向け」・CLAUDE.md・publish-crate スキル・ci.yml の package の
    検査。`scripts/docs-gates.sh` が照合する）に足し、comrak の `=1.2.0` の固定も引き継ぐ
- 結果
  - `crates/hebesu-cli`（0.1.0）。報告・`--fix`・`hebesu.toml`（用語辞書と、使わないルール）・終了コード 0 / 1 / 2
  - `setoka lint` と報告・自動修正の結果が同じことを確かめた（docs の原稿 25 ファイルに逆の辞書を当てて 214 件、エスケープ・表・脚注などを
    混ぜたランダムな原稿 400 ファイルで 8,203 件）
  - 原稿の安全な書き換え（setoka-cli の `rewrite_source` の中身）を kunenbo の `rewrite_file` に移し、両方から使う（kunenbo 0.1.1）
  - setoka と比べていて見つけた不具合も直した: `setoka lint` は、同じ行の前にエスケープ（`\*`）や文字参照（`&lt;`）があると位置が
    ずれ、`--fix` が効かないか、別の文字を書き換えていた（`&lt; 重要なＡＢＣ` が `&lt; 重要CＣ` になる。v0.23.0 にもある）。
    URL をそのまま文言にしたリンクの中も検査しないようにした
  - PR #161 のレビューで直したこと: CR だけの改行が混ざると別の行を書き換える・`[ＡＢＣ]` のようなリンクの定義との対応が切れる・
    文字参照とラベル（`{#fig:x}`）の中を直してしまう・同じファイルを 2 回指すと多数決が狂う・`<tel:…>` などの URI を直してしまう。
  - 自動修正で Markdown の構造が変わる（`**100%**ＡＢＣ` の強調が消える・`１. ` がリストになる・`[ＡＢＣ]` の定義との対応が切れる
    など。`setoka lint --fix` は v0.23.0 も同じ）ので、直した原稿を解析し直し、構造が変わる修正は当てずに報告だけにする。文章の中身も比べる
    （リンクや強調の数が同じまま、別の文字へ移ることがある）。図表のキャプションの種別（`リスト:` など）と、本文のリンクが
    指している見出し（setoka は別のページからのリンクも見る）も保つ
  - URL の中（`**`・`~~`・括弧・全角の文字を含むもの）は検査しない。URL を囲む装飾かどうかは、記号の並びではなく comrak の構文木で決める
  - 2 つのコマンドの規則は、共通の例（`crates/hebesu-cli/tests/markdown/`）を両方のテストが読んで確かめる
  - `setoka check` が、クエリ付きの同じページへのリンク（`?view=full#見出し`）も検査するようになった
  - レビューの指摘が続いたので、進め方を CLAUDE.md「実装とレビュー対応の進め方」に書いた
- 非互換と注意: `setoka lint` の位置の修正と、裸の URL の中を検査しないこと（コマンドは新しい）
- 工数: 中

### 120 検証の小さい穴 ✅

**概要**: v0.23 の作業で見つかった、検証の小さい穴を埋める。`setoka fmt` が原稿を壊す不具合が見つかったので、それも直す。

- やること
  - 整形の冪等のコーパステスト: docs・雛形の原稿と、記法を組み合わせて作った入力で `format(format(x)) == format(x)` と、
    整形の前後で HTML が同じことを確かめる（comrak の `=1.2.0` を外すときの関門にする）
  - `scripts/*.sh` の実行権限を CI で確かめる（v0.23 Phase 115 で外れて deps のジョブで初めて気付いた）
  - 開発コンテナに、検索 wasm の作り直しの道具（wasm-bindgen-cli の musl 版・binaryen）と fuzz の C++ のコンパイラを入れるか
    決める（`.devcontainer/Dockerfile`）
- 判断点（12-31 にユーザが確定）: 固定の例と、決まった種から作る 2,000 件の両方 / 開発コンテナに道具は入れない（wasm の作り直しは
  依存の更新の時だけ・fuzz は CI が実行する）/ 整形で表示が変わるページは整形しない（ブロックごとに残す・既知の制限にする、は選ばない）
- 結果
  - コーパステストは `crates/setoka-core/tests/format_corpus.rs`。冪等・HTML・目次・ラベル・frontmatter・改行コード・lint の結果を比べる
  - 作った原稿の約 18% で表示が変わった（v0.23.0 も同じ）。comrak 1.2.0 の整形が、隣り合う強調（`*注意***重要**の` の太字が消える）・
    `[` に続く URL・`&lt;` を含む URL などを壊す。docs と雛形の原稿では起きていない
  - 整形の前後の HTML を比べ、違うページは書き換えずに警告で行を知らせる。定義リストの説明が段落になる違いだけは許す。
    HTML に出ないものも見る: 列の数を超えた表のセル（`|` のエスケープ忘れで、原稿から消えていた）・抑制コメントの対象
  - 別のエージェントに壊れる入力を探させて直したこと: 脚注の前の抑制コメントが外れる・空のチェック項目の後ろの文が項目に入る・
    コードブロックの中まで記法の復元をする
  - PR #163 のレビューで直したこと: 参照されていない脚注の中は確かめていなかった・抑制の対象を文字の並びで決めていて、脚注が
    無効なときの文章やコードブロックまで飛ばした・文字参照（`&#xFF21;`）が文字に戻って新しい警告が出る。原因は、確かめる側が
    「整形が書くもの」「lint が見るもの」と違う見方をしていたこと。コーパスも、参照の無い脚注・URL を含む原稿の lint・
    `gfm` と `math` を切った設定まで広げた。文字参照は、対象の文字をここで別に決めていて半角の句読点（`&#xFF65;`）が漏れたので、
    hebesu の検査の結果そのもの（用語辞書を含む）をブロックごとに比べるように変えた（警告の行も、原因のブロックを指す）。
    同じ警告が抑制した行から次の行へ移る・置き換えの候補だけが変わるのも見逃していたので、候補と、抑制の対象の行の位置・
    検査の結果も比べる
  - 残る制限: 使われていないリンクの定義（`[ref]: URL`）は整形で消える（docs に書いた）・BOM は消える・`--- `（後ろに空白）で始まる
    frontmatter は区切り線として整形される・同じブロックに用語辞書の語の文字参照が 2 つあると、警告が別の行へ移ることがある
    （`Node&#46;js` の次の行に `&#78;ode`。整形した後は、表示が「Node」の行を指すので正確になる。件数と終了コードは同じ。
    PR #163 の最後のレビューの軽微な指摘で、直さないと 12-31 に決めた）
  - リストの中の抑制コメントの後ろの空行を落とし、項目の段落が無くなる不具合を直した（setoka の後処理）
  - 末尾にある全角空白だけの段落が消える不具合を直した（setoka の後処理）。docs の、CRLF が LF に揃うという古い説明（Phase 87 より前）も直した
  - 抑制コメントの対象を探すとき、全角空白だけの行を空行とみなさない（CommonMark と同じ）
  - llms-full.txt の正規形は整形の前後を比べていない（表示が変わる書き方はそのまま出る。原稿は変えない）
- 非互換と注意: 該当するページは `setoka fmt` で整形されなくなり、`fmt` と `check` が警告を出す（終了コードは変わらない）
- 工数: 小〜中

### 121 mikan と依存の追随（最後） ✅

**概要**: mikan の変更と `cargo update` をまとめ、検索 wasm を 1 回で作り直す。分かち書きのモデルの著作権表示を直す。

- やること
  - 取得の script（`scripts/vendor-vaporetto-model.sh`）が、モデルのアーカイブの `LICENSE`（著作権者）も写し、mikan の crate と
    `_search/THIRD-PARTY-LICENSES.txt` に載せる
  - ワークスペース全体の rustdoc の警告（上の「現状の確認」の 15 件）を直し、
    `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --keep-going` を CI で検査する。mikan と mikan-wasm のソースは
    検索 wasm の入力なので、wasm の作り直しの前に直す
  - `cargo update`（範囲内）。Unicode のデータを持つ依存が上がったら `CACHE_FORMAT_VERSION` を上げる（dependency-update
    スキル）。comrak と DOMPurify の解除の条件（上）を確かめる
  - 検索 wasm と通知を作り直す（1 回）。mikan を 0.4.1 にする
- 判断点（12-31 にユーザが確定）: mikan は 0.4.1 / comrak は 1.2.0 のまま
- 結果
  - 分かち書きモデルの著作権者（配布元の `LICENSE`）を、mikan の crate と `_search/THIRD-PARTY-LICENSES.txt` に載せた
  - rustdoc の警告 15 件を直し、ci.yml の `rustdoc` で検査する
  - `cargo update` は範囲内の 24 件。Unicode のデータを持つ依存は上がらず、`CACHE_FORMAT_VERSION` は 39 のまま
  - 検索 wasm を作り直した（rustc 1.101.0。1,449 バイト増えた）。docs の検索の結果は前と同じ
  - comrak 1.5.0 と mermaid（12 系は 12.4.1 のまま）は、解除の条件を満たしていない
  - PR #165 のレビューの指摘: 通知からモデルの著作権表示が抜けても CI が通っていた。`third-party-licenses.sh check` が、モデルの節と
    テーマの通知（mermaid・KaTeX）を、元のファイルから組み立て直して全文で照合する
- 非互換と注意: なし（通知と wasm だけ。依存の更新で出力が変われば書く）
- 工数: 小〜中

</details>

<details>
<summary>完了済み: v0.23（Phase 108〜115）の内訳</summary>

テーマは「**依存の追随とコードの整理**」（8 つの Phase）。11-28 に策定し、11-30 にユーザがテーマと範囲を確定した。v0.22 の
策定（11-17）で、依存の追随とコードの整理を v0.23 の予定にしていた。出力を変えない整理（108〜110）を先に済ませ、出力が
変わりうる依存の更新を 1 つずつ行った（113 は 111 より先に行った）。comrak は 1.3 以降の整形の不具合のため 1.2.0 に固定した。
リリース判定はすべて満たし（v0.22.0 との dist の差分は、同梱の mermaid・KaTeX と検索のモデル・wasm だけ）、v0.23.0 は 12-13 に
リリースした。以下は計画と各 Phase の記録を、「現在」の節からそのまま移したもの。

### v0.23 の方針

範囲の外に出た依存の新しい版（8 件。うち 2 つは同梱の JS）に追随し、10-12 レビュー・10-07 見直し・10-04 見直しから持ち越した
コードの整理を片付ける。出力を変えない整理を先に済ませ、本文の組み立てを 1 か所にまとめてから、出力が変わりうる依存の更新を
1 つずつ行う。

- **テーマと範囲の決定**（11-28 に判断点を聞いたが応答が無かったので推奨案で仮決めし、11-30 にユーザがそのまま確定した）
  - テーマは「依存の追随とコードの整理」の両方にする。性能（10-07 見直しの E5）と新しい機能は v0.24 の候補にする
  - ほかの項目は足さない。v0.22 で v0.23 の予定にした次の 3 つは v0.24 の候補に移す: ci.yml のシェルの e2e を
    Windows でも動かす（e2e のスクリプト化を含む。v0.22.0 のリリースノートには「v0.23 へ延期した」と書いた）・hebesu を
    単独のコマンドとして出す・client 描画の Mermaid の書き間違いを check で報告する

以下は策定の詳細。

- 動機
  - 依存の新しい版が範囲の外に 8 件ある（下の「現状の確認」）。dependabot は minor / patch だけを組にまとめる設定なので、
    12 月の初めの月次の実行で comrak・minijinja・saphyr・notify の PR が 1 本ずつ来る見込み。vaporetto と wasm-bindgen は
    dependabot の ignore に入れてあり、手で上げないと古いまま残る
  - mermaid 11 系の最新（11.17.2）に入っている DOMPurify・js-yaml・KaTeX の勧告 10 件を、影響しない理由を書いて
    `scripts/vendor-advisories.sh` で除外している。12 系に上げると除外を外せる見込み
  - 10-12 レビューの R6・R7・R10 の残り、10-07 見直しの E4、10-04 見直しの「同じ処理が 2 か所にある」を、v0.22 で
    v0.23 の予定にした。R6（本文の組み立て）は comrak の更新で直す所と同じなので、先に整理しておくと comrak の
    差分を読みやすい
- ゴール: 範囲の外の依存 8 件が新しい版になり（延期したものはリリースノートに書く）、`cargo update --dry-run` で更新が
  無い。持ち越しの整理 5 件（R6・R7・R10 の残り・E4・同じ処理が 2 か所）が片付いている。v0.22.0 からの出力の差分は
  依存の更新から来る意図したものだけで、理由を記録している
- 変わるもの
  - setoka-core の本文の組み立て（`markdown/`）と合成ページの型（`Page`）。setoka の crate は公開しないので、
    crate の間の API は変えてよい
  - 依存の版と Cargo.lock・同梱の JS（mermaid・KaTeX）・検索のモデルと wasm・第三者のライセンスの通知・
    `dependabot.yml` の ignore・vendor の勧告の除外
  - 公開している crate の版: shikuwasa・jabara・mikan と、shikuwasa の版しだいで amanatsu（tankan は 110 の判断しだい）。
    jabara は公開のエラー `ServerError::Notify` が `notify::Error` を持つので 0.2.0。shikuwasa は saphyr の型を公開 API に
    出していない（11-28 に確認）ので、動作が変わらなければ 0.1.1 で足りる（変わるなら 0.2.0）。amanatsu は shikuwasa で
    YAML を読むので、その版は既存の入力と出力の HTML が変わるかで決める（113 の判断点）。mikan は利用者が渡す
    モデルの形式が変わるので 0.4.0
  - 出力: comrak・mermaid・KaTeX・分かち書きの変化の分だけ変わりうる（minijinja は変えない見込み）。本文 HTML か
    検索 tf が変わったら `CACHE_FORMAT_VERSION` を上げる。MSRV（1.99）は据え置く見込み（新しい版がより新しい rustc を
    要るなら判断点にする）
- Phase は「108 本文の組み立ての整理 → 109 合成ページの型 → 110 小さい整理 → 111 comrak 1.x → 112 minijinja 3 →
  113 汎用ライブラリの依存 → 114 検索 → 115 図と数式」の順
  - 108〜110 は出力を変えない整理。先に済ませると、111 以降の差分が依存の更新から来たものだけになる
  - 108 を 111 より前に置くのは、comrak の API の変更で直す所（ノードの生成と組み替え）を 108 で 1 か所にまとめるため
  - 113 は publish の順序がある（amanatsu は crates.io の shikuwasa に依存するので、shikuwasa の版を 0.2.0 に上げるなら、
    shikuwasa を publish してから amanatsu を publish する）。PR は 1 本でよい（113 の「やること」）
  - 12-08 に 113 を 111 より先に行うことにした（出力を変えない見込みで、111・112 と触る所が別。開いたままの dependabot の
    PR を片付けるため。ユーザが決めた）。実際の順序は 108 → 109 → 110 → 113 → 111 → 112 → 114 → 115
  - 114 は検索 wasm の作り直しを 1 回にまとめる（vaporetto 0.7・wasm-bindgen 0.2.130・mikan の `clippy.toml` の解消・
    `make_excerpt` のテストは、どれも wasm の作り直しが要る）
  - 115 を最後に置くのは、見た目の確認をユーザがブラウザで行うため（ほかの Phase をその確認で待たせない）
  - dependabot の major の PR（12 月の初めに来る見込み）は、対応する Phase で片付けて閉じる。Phase より前に来た PR は
    マージせずに置いておく
  - 着手時に判断点を決めてから実装する。応答が無いまま推奨案で進めた判断点は「仮決め」と PR と ROADMAP に書く
- 入れないもの（v0.24 の候補）: 上の決定で移した 3 つ（Windows のシェルの e2e とスクリプト化・hebesu の CLI・
  client 描画の Mermaid の check）・10-07 見直しの E5（静的ファイルを毎回読む・sha256 を何度も計算する）・API 仕様の
  check で文書の中の参照も見る・書き手の機能（非破壊 `init`・PR 検証 CI の雛形・Admonition のラベル）・長い関数
  （R6 で `render_body_html` は短くなる）・性能の気になる点・E1・F2・F3・F5・F8
- **リリース判定**（すべて満たしたらリリースする。どれもタグの前に確かめられる）
  - 範囲の外の依存 8 件が新しい版になっている（延期したものはリリースノートに書き、判定から外す）。
    `cargo update --dry-run` で更新が無く、dependabot の開いた PR が無く、cargo-deny と deps.yml が通る（111〜115）
  - 「レビューからの持ち越し」の R6・R7・E4・R10・同じ処理が 2 か所 が、取り消し線と行き先になっている（108〜110・114）
  - v0.22.0 の setoka と今の setoka で docs と雛形のサイトの dist を比べ、差分がすべて意図した変化で、理由を
    記録している（108〜110 と 113 は差分が無い）
  - ブラウザのテスト（`tests/browser/`）・test-cross（Windows・macOS）・docs ゲート・`docs_excerpt` が通る
  - 仮決めのままの判断点が無い（残すならリリースノートに書く。計画の 2 つの仮決めは 11-30 に確定済み）
  - crates.io への公開は判定に入れない（setoka のリリースと非同期。setoka はワークスペースの path で使う）
- **リリース判定の確認**（12-13。main 6cf21a3）
  - 依存: 範囲の外の 8 件のうち 7 件（minijinja 3・saphyr 0.4・notify 9・vaporetto 0.7・wasm-bindgen 0.2.130・mermaid 12・
    KaTeX 0.19）は最新。comrak は 1.2.0 に固定した（1.3.0 以降の整形が `setoka fmt` の冪等性と原稿の意味を壊すため。Phase 111。
    リリースノートに書く）。範囲内は PR #148 の `cargo update` で上げ、`cargo update --dry-run` の更新は無い。dependabot の
    開いた PR は無い。cargo-deny と deps.yml（12-13）は通る
  - 持ち越し: R6・R7・E4・R10・同じ処理が 2 か所 がすべて取り消し線と行き先になっている
  - v0.22.0 との比較: v0.22.0 のタグ（703d675）の setoka と今の setoka で、今の docs と `setoka new` の雛形のサイトを同じ原稿で
    ビルドして比べた。差分はどちらも次の 10 ファイルだけで、すべて意図した変化。HTML・llms-full.txt・検索の索引のシャード・
    `terms.fst` は同じ
    - `_assets/vendor/mermaid.min.js`・`_assets/vendor/katex/`（2 ファイル）・`_assets/vendor/THIRD-PARTY-LICENSES.txt`・
      `_assets/js/mermaid-init.js`: mermaid 12.4.1・KaTeX 0.19.1 と 11 の見た目を保つ設定（115）
    - `_search/model.zst`・`_search/manifest.json`（モデルの SHA-256 と内容のハッシュ）・`_search/search_bg.wasm`・`_search/search.js`・
      `_search/THIRD-PARTY-LICENSES.txt`: vaporetto 0.7 のモデルと作り直した検索 wasm（114・PR #148。分かち書きは変わらない）
    - docs と雛形の原稿は、今の setoka の `setoka fmt --check` が通る。comrak 1.2 の仕様の変化（記号だけの見出しの id など）・
      地の文の `$` の書き換え・Unicode 18 の見出しの id は、docs と雛形の原稿では当たらない
  - ブラウザのテスト・test-cross（Windows・macOS）・docs ゲート・`docs_excerpt` は、最後の PR（#148）の CI で通っている
  - 仮決めのままの判断点は無い
- **非互換と注意に書く見込みのもの**
  - comrak・mermaid・KaTeX の更新による、本文の HTML と図・数式の見た目の変化。comrak の整形の結果が変われば、
    `setoka fmt` が原稿を書き換える（`setoka check` が整形の差分を報告する）
  - minijinja 3（112）: デフォルトテーマの HTML は変わらない。`theme/` で上書きしたテンプレートでは、次の書き方の結果が
    変わる（Jinja2 に合わせた変更）: `round` が偶数への丸め（`2.5 | round` が `3.0` から `2.0` に）・`title` が `'` の後を
    大文字にしない（`Don'T` → `Don't`）・リストやマップをそのまま出力したときの文字列の引用符が `'` に・`~` でつないだ
    `| safe` の文字列をエスケープしない・0 での割り算が `inf` からエラーに（ビルドが失敗する）・割る数が負のときなどの
    `//` と `%`（`7 // -2` が `-3` から `-4` に、`-7.5 % 2` が `-1.5` から `0.5` に。Python と同じ）・未定義の変数に `length`・`first`・
    `last`・`items` を使うとエラーでビルドが止まっていたのが、`0`・空・空の並びになる（変数名の書き間違いや、404 ページの
    ように渡していない変数（`breadcrumbs` など）を使ったときに気付きにくくなる。PR #142 のレビュー指摘）。docs の
    「互換性と更新」の「約束しないもの」に、テンプレートの言語（minijinja）の版を足した
  - mermaid 12・KaTeX 0.19（115）: client 描画の図は mermaid 12.4.1 で描く。必要なブラウザは Safari 17.4 以降。
    `mermaid.min.js` は約 5.5 MB（gzip 後で約 1.66 MB。11.17.2 より約 680 KB 増える）。テーマの `mermaid-init.js` が
    11 までの見た目（レイアウト dagre・`look: classic`・ラベルの折り返し幅）を保つが、mindmap は配置が放射状から木の形に
    変わる。テーマの `mermaid-init.js` を `theme/` で上書きしているサイトは、mermaid 12 の既定の見た目（ELK・新しい
    見た目）になる。KaTeX 0.19 は見た目は変わらない（フォントに無い文字の警告の出し方だけ）
  - 検索（114。vaporetto 0.7）: モデルの形式が変わる（分かち書きは変わらない）。
    `search.dictionary` で 0.6 の形式のモデルを指定しているサイトは、ビルドが `search.dictionary` とファイル名と変換の手順を
    示すエラーで止まる（vaporetto の `convert_bincode_model` で変換するか、vaporetto 0.7.0 のリリースのモデルに替える。docs の
    「設定」の search）。mikan 0.4.0 はモデルの形式が変わる（mikan に自分でモデルを渡している利用者は 0.7 の形式に替える）
  - `CACHE_FORMAT_VERSION` を上げたら、最初のビルドが全ページを作り直す
  - frontmatter と API 仕様の YAML の読み方（113。saphyr 0.4）: 今までエラーだった `:` の後のタブ（値の前）・フローの値の
    末尾の `-`・フローの明示のキーの後のタブが読めるようになる。ブロックスカラーの値の型のエラーの位置が `|` / `>` を指す。
    今まで読めていた値は、1 つの場合を除いて変わらない。例外は、ファイルの末尾が改行の無い字下げだけの行で終わる
    ブロックスカラー（`|` / `>`）で、値の末尾の改行が 1 つ減る（API 仕様のファイルの `title: |` なら、HTML のタイトルの
    末尾の改行が 2 つから 1 つになる。frontmatter は閉じの `---` の前に改行があるので当たらない）
  - 本文のキャッシュの形式の版を上げる（v35。113）ので、最初のビルドが全ページを作り直す
  - comrak 1.2（111）: 数式が有効なとき、`setoka fmt` が文中の数式でない `$` を `\$` に書き換える（表示は同じ。地の文に
    `$` がある既存のサイトは、`setoka fmt` を実行するまで `setoka check` が整形の差分で終了コード 1 になる）。用語集・
    検索結果ページの見出しの `$` もエスケープするので、`$x$` のような用語は数式ではなく文字のまま出る。1.x の仕様の
    変化: 記号だけの見出しの id が空から `-1` に（以降の番号もずれる）・同じ脚注を 2 回定義すると最初の定義だけを使う・
    `>[!NOTE]`（`>` の後の空白なし）が注記になる・`- [x]*a*`（`]` の後の空白なし）がタスクにならない・表のセルの
    `\\|` で列が終わる・`_www.example.com_` が自動リンクになる・複数行のインライン数式の改行が HTML に残る（TeX の
    `%` のコメントが行の終わりで切れる）。本文のキャッシュの形式の版を上げる（v36）。comrak は 1.2.0 に固定している
    （1.3.0 以降の整形が `setoka fmt` の冪等性と原稿の意味を壊すため。Phase 111 の「調べた結果」）
  - Unicode 18（リリースの前の `cargo update`。PR #148）: Unicode 18 で新しく割り当てられた文字（U+1B123 など）を含む見出しの
    id が変わる（その文字が id に残り、続く同じ名前の見出しの番号もずれる）。ページ内のリンクや外のサイトからのリンクが
    その見出しを指していれば直す。本文のキャッシュの形式の版を上げる（v37）ので、最初のビルドが全ページを作り直す
    （PR #149 のレビュー指摘）
- **ユーザの作業**

  | 作業 | Phase | 時期 |
  | --- | --- | --- |
  | ~~テーマと範囲（2 つの仮決め）を計画の PR で確かめる~~ 11-30 に確定済み | — | 計画の PR のレビュー |
  | 各 Phase の判断点を決める | 108〜115 | 着手時 |
  | shikuwasa・jabara を publish する（`publish-crate` スキル）。shikuwasa を 0.2.0 にしたら、その後に amanatsu も | 113 | 113 の PR のマージ後 |
  | mikan を publish する（tankan は 110 で版を上げたら） | 110・114 | それぞれのマージ後（まとめてもよい） |
  | mermaid・KaTeX の見た目をブラウザで確かめる | 115 | 115 の PR |

### 現状の確認（11-28）

- 依存（main 703d675）: semver の範囲の中は Cargo.lock に入っている（`cargo update --dry-run` で 0 件）。勧告・issue・
  開いた PR は 0 件。範囲の外の新しい版は次の 8 件。更新の前の版（出力の比較や変更点を読むときに使う版）は
  「Cargo.lock」の列で、「要求」の列は Cargo.toml に書いた指定（同梱の JS は vendor した版）

  | 依存 | 要求 | Cargo.lock | 新しい版 | 使う crate | 注意 |
  | --- | --- | --- | --- | --- | --- |
  | comrak | 0.59 | 0.59.0 | 1.2.0 | setoka-core | 凍結した選択（版は上げてよい）。本文 HTML が変わりうる |
  | minijinja | 2.21 | 2.24.0 | 3.1.0 | setoka-render | テーマのテンプレートを上書きしている利用者に関わる |
  | saphyr / saphyr-parser | 0.3.3 | 0.3.4 | 0.4.1 | shikuwasa（→ amanatsu） | frontmatter と API 仕様の読み方 |
  | notify | 8.2 | 8.2.2 | 9.0.0 | jabara | 8.2 に留めていたのは 9 が rc だったため |
  | vaporetto / vaporetto_rules | 0.6 | 0.6.5 | 0.7.0 | mikan | モデルの形式が変わる。dependabot で ignore 中 |
  | wasm-bindgen | =0.2.126 | 0.2.126 | 0.2.130 | mikan-wasm | 版を完全一致で固定。dependabot で ignore 中 |
  | mermaid（同梱の JS） | — | 11.17.2 | 12.4.0 | setoka-theme | 下の「今後の候補」の「mermaid 12 系への更新」 |
  | KaTeX（同梱の JS） | — | 0.18.11 | 0.19.1 | setoka-theme | 数式の見た目 |

- コードの整理（main 703d675 で数えた）
  - R6: `render_body_html`（`crates/setoka-core/src/markdown/mod.rs`）は 292 行。`NodeHtmlBlock` の生成が 5 か所・
    `arena.alloc(AstNode::new(..))` が 4 か所あり、同じ 11 行のクロージャを 2 回定義している。comrak の API を使うのは
    `markdown/` の 6 ファイル（`mod.rs`・`collapse.rs`・`fragment.rs`・`heading.rs`・`reading.rs`・`tabs.rs`）で、
    CLAUDE.md の「`markdown/mod.rs` が comrak を触る唯一の場所」は今の実装と合わない
  - R7: 否定のフィルタ（`!….is_generated()`）が、テストを除くコードに 24 か所（setoka-core 11・setoka-cli 10・
    setoka-render 3。10-12 は 21 か所）
  - E4: `rel_to_slash`（`urlpath.rs`）を使わずに rel を `/` 区切りにしている所が 8 か所（`cache.rs` の `rel_str` は
    中身が同じ写し）
  - R10 の残り: `build_once` の同義語の合成と丸めにテストが無い / `resolve.rs` の保護対象の配列とエラー文言の match が
    別で、`_ =>` が `.setoka` の文言 / `BuildCache::meta(&str, &str)` / `collect_sections` の `sections.last_mut().unwrap()`
    が 6 か所 / tankan の前置き行を飛ばす処理が 11 か所・frontmatter の `title:` の扱いが 10 か所・SVG のルート要素が
    9 か所 / mikan の `make_excerpt`（135 行）に参照実装と比べるテストが無い。cli の run 関数のテストは v0.22 Phase 101 で
    済んだ
  - 同じ処理が 2 か所: `escape_html` が amanatsu（`lib.rs`）と setoka-core（`markdown/mod.rs`）にある。mermaid / math の
    言語の集合は、setoka-core の `is_special_render_lang` と setoka-render の `highlight.rs` の分岐をコメントで同期させて
    いるだけ（openapi / jsonschema は `SPEC_LANGS` とテストで縛っている）
  - E5（v0.24 の候補）: 静的ファイルを、変わっていなくても毎ビルド全部読む（1 ファイルで最大 2 回）。原稿の sha256 を
    1 ページで 4〜7 回計算する

### 108 本文の組み立ての整理 ✅

**概要**: `render_body_html` のノードの生成を 1 つの関数にまとめ、記法ごとの組み替えを各記法のモジュールへ移す
（10-12 レビューの R6）。あわせて 10-04 見直しの「同じ処理が 2 か所にある」の残り（`escape_html` と、mermaid / math の
言語の集合）を片付ける。出力は変えない。

- 現状: 上の「現状の確認」の R6 と「同じ処理が 2 か所」。タブ・折りたたみ・用語集の解析は `tabs.rs`・`collapse.rs`・
  `glossary.rs` にあるのに、組み替えは `mod.rs` にあり、記法を 1 つ変えると 2 ファイルを直す
- やること
  - ノードの生成（`HtmlBlock` への差し替えと `arena.alloc`）を 1 つの関数にまとめ、2 回ある同じクロージャを 1 つにする
  - 組み替えを各記法のモジュールへ移す。**適用の順序は `render_body_html` に残す**（タブの判定は展開の前・分量は
    展開の後に数える・用語集の `<abbr>` はほかの適用がすべて終わった後、の制約が記法をまたぐため）。本体は約 150 行に
    なる見込み
  - `escape_html` の 2 つの扱いを決める。setoka-core は amanatsu に依存しない（依存の向きは凍結）ので、1 つにするには
    向きを変えることになる
  - mermaid / math の言語を enum にし、setoka-render の分岐を網羅の match にする
  - CLAUDE.md の「`markdown/mod.rs` が comrak を触る唯一の場所」を「`markdown/` の配下だけ」に直す
  - 出力が変わらないことを、スナップショット・キャッシュの指紋・docs と雛形のサイトの dist で確かめる
- 判断点: ノードの生成の関数の引数と、各記法のモジュールから呼ぶ口 / `escape_html` を 2 つのままにして、両方のテストに
  同じ入力と期待値の表を置くか、setoka-core が amanatsu に依存するか（CLAUDE.md の凍結した依存の向きを変えることになる）
- 非互換と注意: なし（出力を変えない）
- 工数: 中
- 決定（11-30。ユーザが推奨案で決めた）
  - 組み替えは各記法のモジュールへ移す（R6 の対処案のとおり）。glossary.rs の冒頭の「comrak を触らない純関数だけを
    持つ」の規律は書き直す
  - ノードの生成は `markdown/mod.rs` の関数 3 つ（`new_node`・`new_html_block`・`replace_with_html`）。各記法の
    モジュールは引数で arena を受ける（型は増やさない）
  - `escape_html` は 2 つのまま、setoka-core の側を公開（`#[doc(hidden)]`）し、両方に依存する setoka-render のテストで
    同じ入力に同じ結果を返すことを確かめる（片方だけ変えると落ちる）
- やったこと
  - `render_body_html` は 292 行から 125 行になった。残したのは適用の順序（1 タブの成員 → 2 断片の展開 → 3 分量 →
    4 コードブロック・キャプションの差し替えと参照の補完と URL の書き換え → 5 タブ → 6 折りたたみ → 7 用語集）と、
    4 の 1 回の走査。組み替えは `fragment::expand_all`・`tabs::collect_members` / `tabs::group`・`collapse::expand_all`・
    `glossary::insert_abbr`（`collect_abbr` も glossary.rs へ移した）。折りたたみの対象は 4 の走査で集めていたのを、
    6 の時点で集めるようにした（4・5 は Alert のノードを変えないので同じものが集まる）。断片の候補は言語だけで絞り
    （`fence::fence_lang`）、メタは断片のフェンスでだけ解釈する。タブの成員の判定は `member_label` の 1 回にした（どちらも
    PR #117 のレビュー指摘。分けた走査で表示メタ付きのフェンスを 2 回解釈していた）
  - `SpecialLang { Mermaid, Math, ApiSpec }`（setoka-core）。`is_special_render_lang` はこれを引き、setoka-render の
    `highlight.rs` の `render` は網羅の match で分ける。設定で無効にしたときの扱いは今までどおり
  - setoka-render のテスト `エスケープは_setoka_core_の写しと同じ結果を返す`（ASCII の全文字と、日本語・絵文字・
    実体参照らしい文字列）
  - CLAUDE.md（comrak を触る場所・特別レンダリング言語・HTML エスケープ・`<abbr>` の順序）と `add-markdown-feature`
    スキル（組み替えの関数の置き場所とノードの作り方）を直した
  - 確認: テスト 1,227 件（前より 2 件増）・スナップショットとキャッシュの指紋は変わらない。main（6fe6879）の setoka と
    今の setoka で docs（312 ファイル）と雛形のサイト（91 ファイル）の dist をビルドし、バイト単位で同じ。記法の
    組み合わせも、試験用のプロジェクト（折りたたみの中のタブ・入れ子の折りたたみ・タブと折りたたみと用語を含む
    断片・`file=` の無い断片・読めない断片・2 つのタブの間の空の断片・空テキストのラベル参照・画像の alt と表の中の
    用語）を同じ 2 つの setoka でビルドし、dist とログがバイト単位で同じ

### 109 合成ページの型 ✅

**概要**: 合成ページ（用語集・検索結果ページ）の `Page.src` を、実在するファイルのパスとして取り出せなくする（10-12
レビューの R7）。書き込みの経路で除外を書き忘れたらコンパイルが止まるようにし、原稿を扱う処理は原稿だけを返す関数で
ページの一覧をたどる（v0.23 の計画では診断の経路もコンパイルで止める書き方だった。下の「やったこと」）。出力は変えない。

- 現状: 合成ページの `Page.src` は実在しないパスで、`fmt` / `lint --fix` の書き込み・lint・診断のリンク元などから
  外すのは、否定のフィルタ（`!….is_generated()`）の 24 か所（上の「現状の確認」）。書き忘れてもコンパイルが通る
  （CLAUDE.md の「合成ページ」）
- やること: ページの出どころを `PageOrigin { File(PathBuf), Generated(GeneratedKind) }` にし、ファイルのパスは
  `source_file() -> Option<&Path>` からだけ取れるようにする。否定のフィルタ 24 か所を、`source_file()` が `Some` の
  ページだけを扱う書き方に直す。CLAUDE.md の「合成ページ」の節を直す
- 判断点: `Page` のフィールド（`src`・`generated`）の変え方（setoka-render・setoka-index・setoka-cli が使う）/
  リンク元の表示などパスの文字列だけが要る所（`rel`）をどうするか
- 非互換と注意: なし（出力を変えない）
- 工数: 中
- 決定（12-02。ユーザが推奨案で決めた）
  - `src` と `generated` を `pub origin: PageOrigin { File(PathBuf), Generated(GeneratedKind) }` の 1 つにする。
    パスは `source_file() -> Option<&Path>` か `origin` の網羅の match でしか取れない。種別は `generated()`
  - 原稿を扱う処理は、setoka-core の `source_pages(pages)`（原稿のページとパスの組を返す）でページの一覧をたどる。
    1 ページについての条件（編集リンク・読了時間・nav の並び順など）は `is_generated()` のまま
  - `rel` は両方のページに残す（合成ページの `rel` は設定の route から作った名前で、route の衝突の診断などに使う）
- やったこと
  - `Page.origin`・`PageOrigin`・`Page::source_file` / `generated`・`source_pages`（setoka-core の model.rs）。
    `src` を読んでいたのは fmt と lint --fix の書き込みだけで、どちらも `source_pages` が返すパスで書く
    （lint --fix の書き込みの関数は `(ページ, パス, 本文)` を受ける）
  - 否定のフィルタ 24 か所のうち 20 か所を `source_pages` に替えた（一覧の否定のフィルタ 19 か所 = setoka-core 9・
    setoka-render 1・setoka-cli 9 と、check の文書規約と整形差分のループ（`collect.rs`。1 ページずつ `!is_generated()` を
    見ていた））。残り 4 か所は 1 ページについての条件で `is_generated()` のまま（`aliases.rs` の
    `validate_url_case` の 2 か所・`pipeline.rs` の編集リンク・`context.rs` の読了時間）
  - **コンパイルで止まるのは原稿のパスを使う所だけ**（書き込み）。`source_file()` が `Option` を返すので、合成ページを
    考えずにパスへ書くとコンパイルが通らない。一覧から合成ページを外すのは、`source_pages` を使う決まり（CLAUDE.md）で、
    `build_source_pages` の結果（合成ページを含む）をそのままたどっても診断の経路はコンパイルが通る
  - テスト: `source_pages` が原稿だけをパスと一緒に返すこと・合成ページは原稿のパスを持たないこと（model.rs）。
    テスト 1,229 件（前より 2 件増）。スナップショットとキャッシュの指紋は変わらない
  - 確認: main（0b147e8）の setoka と今の setoka で、docs（312 ファイル）・雛形のサイト（91 ファイル）・108 の試験用の
    プロジェクトの dist とビルドのログ、試験用のプロジェクトと docs の `check --format json`、試験用のプロジェクトの
    `lint --format json` と `fmt --check` の出力がバイト単位で同じ。用語集のあるプロジェクトで `fmt` と `lint --fix` を
    実行しても `content/glossary.md` を作らない
  - CLAUDE.md の「合成ページ」と「fmt と診断」の節を直した

### 110 小さい整理 ✅

**概要**: 10-07 見直しの E4（rel を `/` 区切りにする変換を `rel_to_slash` の 1 つにする）と、10-12 レビューの R10 の
残り（mikan の `make_excerpt` は 114 で行う）を片付ける。出力は変えない。

- 現状: 上の「現状の確認」の E4 と R10 の残り
- やること
  - E4: 手書きの変換 8 か所と `cache.rs` の `rel_str` を `rel_to_slash` に替える
  - `build_once` の同義語の合成と丸め（`IndexParams` の組み立て）を純関数に出してテストを書く
  - `setoka_config::load` の保護対象の配列にエラー文言を入れ、`_ =>` の文言を無くす
  - `BuildCache::meta` の 2 つの `&str` を型（`SourceHash` など）で分ける
  - `collect_sections` の `sections.last_mut().unwrap()` 6 か所を、状態の構造体にして消す
  - tankan: 前置き行を飛ばす処理（11 か所）・frontmatter の `title:` の扱い（10 か所）・SVG のルート要素（9 か所）を
    `common/` の 1 つずつにまとめる。今の動作のまま（`title:` の引用符を外すのは packet だけ）まとめ、SVG が変わらない
    ことを corpus のスナップショットで確かめる
- 判断点: tankan の共通化の範囲と版（動作を変えなければ 0.2.3。`title:` の引用符の扱いを図種の間でそろえると、
  引用符付きの title の SSR の図が変わるので、そろえるなら 0.3.0 にして setoka は `CACHE_FORMAT_VERSION` を上げる）/
  drafts・force の bool が 7 段そのまま渡る件も扱うか
- 非互換と注意: なし（setoka の出力を変えない）
- 工数: 中（それぞれは小）
- 決定（12-06。ユーザが推奨案で決めた）
  - tankan は今の動作のまま、前置き行の処理と SVG のルート要素を `common/` の 1 つずつにまとめる（`title:` の値の扱いは
    図種ごとに今のまま）。公開 API も出力も変えないので 0.2.3
  - PR を 2 本に分ける（先に setoka の側、次に tankan の側）
  - drafts・force の bool も扱う（構造体にまとめる）
- やったこと（1 本目 = setoka の側）
  - E4: 手書きの変換 8 か所（`lib.rs`・`cache.rs` の `rel_str`・`pipeline.rs` の 2 か所・`assets.rs`・cli の `build.rs`・
    `fmt.rs`・`diag.rs`）を `urlpath::rel_to_slash` に替えた（`Path::iter` と `components` は同じ要素を返すので、
    結果の文字列は変わらない）
  - `BuildCache::meta` / `store_meta` は `(&Path, &SourceHash)` を受ける（`SourceHash` は原稿の SHA-256 の型。
    `BuildCache::source_hash`（`String` を返す）は消した）。キャッシュのファイル名とエントリの中身は変えていないので、
    今までのキャッシュをそのまま読む（main の setoka が作ったキャッシュでヒットすることを確かめた）
  - `build_once` の索引の設定を `index_params` に出し、同義語の並び（用語の辞書 → 検索の同義語）と値の丸めのテストを
    2 件足した
  - `setoka_config::load` の保護対象と文言を 1 つの配列にし、対象ごとの文言のテストを足した
  - `collect_sections` を `SectionCollector`（閉じたセクションと今のセクションを分けて持つ）にし、`unwrap` を無くした
  - `--force`・`--drafts` を `BuildFlags` にまとめ、main から `build` / `dev`・`build_once`・`WatchBuild`・
    `report_problems`・`build_problems` まで渡す（`force` を見るのは最初の `BuildSession::new` だけ）
  - 確認: テスト 1,232 件（前より 3 件増）。main（e948691）の setoka と今の setoka で、docs（312 ファイル）・雛形の
    サイト（91 ファイル）・試験用のプロジェクト（用語集・タブ・折りたたみ・断片・draft・用語の辞書・同義語）の dist と
    ログ（`--drafts` の有無の両方）、`check` / `lint` の JSON、`fmt --check`、`setoka search` の結果がバイト単位で同じ
  - 1 本目は PR #127 でマージ済み（12-06。a212e4f）
- やったこと（2 本目 = tankan の側）
  - 前置き行の飛ばし方を `common/lines.rs` の `lines`（frontmatter の行と本文の行を返す）にまとめ、10 図種の
    パーサと `kind.rs` の図種の判別（`header_line`）の 11 か所の写しを置き換えた。frontmatter の `title:` の値の
    読み方は図種ごとに今のまま（`split_text`・`trim`・`trim_line`・packet だけ引用符を外す）。packet は frontmatter の
    `config:` も今までどおり読む。`lines` のテストを 4 件足した
  - SVG のルート要素の開始タグを `common/svg.rs` の `write_root_open` にまとめ、9 図種の写しを置き換えた
  - tankan を 0.2.3 にした（公開 API と出力は変えない。publish はユーザ）
  - `tankan-add-diagram` スキルと CLAUDE.md（tankan の設計原則）に、図種を足すときはこの 2 つを使うことを書いた
  - 確認: テスト 1,236 件（前より 4 件増）・tankan の corpus のスナップショットは変わらない・
    `cargo check -p tankan --target wasm32-unknown-unknown` と `cargo package -p tankan` が通る。main（a212e4f）の
    setoka と今の setoka で、corpus の 100 個の図（SSR 92・未対応でクライアント描画にする 8）を `backend = "ssr"` で
    ビルドした dist とログ、docs と雛形のサイトの dist がバイト単位で同じ

### 111 comrak 1.x ✅

**概要**: comrak を 0.59 から 1.x（11-28 の最新は 1.2.0）へ上げる。本文 HTML が変わりうるので、スナップショットの
差分を目で確かめ、変わったら `CACHE_FORMAT_VERSION` を上げる。

- 現状: comrak は凍結した選択（CLAUDE.md の「凍結した設計判断」）で、onig を引かないよう `default-features = false`
  にしている。dependabot の組 `render-output` は minor / patch だけなので、1.x の PR は別に来る見込み。これまでの更新
  （0.55 → 0.56・0.56 → 0.59）では autolink の解釈・位置情報・テーブルの描画が変わり、`CACHE_FORMAT_VERSION` を
  上げた（`cache.rs` の記録）
- やること: 0.59 から 1.2 までの変更点（上流の CHANGELOG）を読み、API の変更（オプションの構造体・ノードの型・
  `format_html` 系）に追随する。`default-features = false` で onig を引かないこと（`deny.toml` の bans）と、使っている
  拡張（`cjk_friendly_emphasis`・front matter・脚注など）が残っていることを確かめる。整形（`format_commonmark`）の
  結果が変わると利用者の原稿が `setoka fmt --check` で差分になるので、docs と雛形の原稿で確かめる。CLAUDE.md の
  comrak の注意（`render.r#unsafe`・`header_id_prefix` など）を直す
- 判断点: 変わる出力（本文 HTML と整形の結果）を受け入れるか / 1.x で増えた拡張を使うか（使うなら別の Phase にする）
- 非互換と注意: 本文 HTML の変化 / 整形の結果が変われば `setoka fmt` が原稿を書き換える / `CACHE_FORMAT_VERSION` を
  上げれば最初のビルドが全ページを作り直す → 上の「非互換と注意に書く見込みのもの」の comrak 1.2 の項
- 工数: 中
- 調べた結果（12-12。最新は 1.4.0）
  - 1.4.0 は使えない: CommonMark の整形が、強調の前後の文字を数値文字参照に変えるときに `cjk_friendly_emphasis` を
    見ない。docs の原稿が `これは**「重要」**です` → `これ&#12399;**「重要」**&#12391;す` になる（上流に issue は無い）
  - 1.3.0 も使えない（PR #134 のレビュー指摘で分かった）。整形が、脚注のラベルの `$` を整形のたびにエスケープし直す
    （`[^$100]` → `[^\$100]` → `[^\\\$100]`。冪等でない）・複数行のインライン数式を 1 行にする（1.2 から HTML は改行を
    保つので、`$x % comment⏎+y$` は描画が `x+y` から `x` に変わる）・情報文字列の `&` を `&amp;` にする。また 1.3.0 の
    整形は段落の中の `$$`…`$$` の改行も空白に変えるので、改行を保つには拡張 `math_dollars_block` が要るが、この拡張は
    `$$x + y` の次の行の `$$` をブロック数式の開始として読み、後ろの見出しとリンクを数式に取り込む（リンク検査からも消える）
  - 1.2.0 ならこの 5 つはどれも起きない（main と比べて確かめた）。1.3.0 で直った勧告 GHSA-4ph3-gfgp-5p93
    （`format_commonmark` が読み直すと別の文書になる。リンクの URL の文字参照が `javascript:` のリンクになる等）は
    1.2.0 に残るが、今の 0.59 にも当てはまり、setoka は原稿を信頼する前提（`render.unsafe` で生の HTML をそのまま出す）
    なので実害は小さい。ほかの 2 つ（GHSA-3cq8 = HEEx の拡張で setoka は使わない・GHSA-7f8r = 1.0.0-rc.1〜1.1.0 だけ）は
    当たらない。RustSec には載っていない
- 決定
  - 12-12（仮決めの後、ユーザが推奨案のまま確定）: comrak 1.3.x ＋ `math_dollars_block`
  - 12-12（PR #134 のレビュー指摘を受けて、ユーザが推奨案で決め直した）: **comrak 1.2.0 に固定し、拡張は使わない**。
    1.3 以降は dependabot で ignore し、整形が直った版が出たら手で上げる
  - 1.x の仕様の変化（見出しの id・脚注・注記・表・自動リンク・インライン数式の改行・`$` のエスケープ）は受け入れる
  - 上流（comrak）へは報告しない（12-12。文案を作って見たうえでユーザが決めた）。直った版が出るのを待つ
- やったこと
  - Cargo.toml: comrak `=1.2.0`（理由をコメントに書いた）。依存の crate は増えない（cargo-deny の bans・licenses・
    sources が通る。onig を引かない）。dependabot.yml に comrak の `>= 1.3.0` の ignore を足した
  - API の追随は 2 か所: `HeadingAdapter::enter` の引数（位置は `HeadingMeta` が持つ）・`NodeHtmlBlock` を `new` で
    作る（構造体が `#[non_exhaustive]`。種別は今までどおり 6）
  - 用語集・検索結果ページの見出し（`escape_heading`）は、数式が有効なとき `$` もエスケープする（1.2 の整形に合わせる。
    `$x$` のような用語は数式ではなく文字のまま出る）
  - `setoka fmt` の冪等を、整形を繰り返して保証する（`markdown::format_document` が出力を整形し直し、変わらなくなるまで。
    上限 4 回）。1.2 の整形は、空行の無い定義リストの説明に箇条書きが続く原稿（箇条書きは説明の中に残る。0.59 は
    説明の外へ出していた）と、数式の直後の数字の文字参照（`$x$&#50;`。0.59 から 1 回目で数式でなくなる）で、
    1 回では正規形にならない（PR #134 の 2 回目のレビュー指摘）。上限までに変わらなくならないページは、整形のパニックと
    同じく警告を出して原稿のまま返す（情報文字列の重なった文字参照 `&amp;amp;…` は 1 回ごとに 1 段ずつ外れる。0.59 から。
    3 回目の指摘）
  - テスト: 日本語の約物に隣接した強調 8 通りを整形が変えないこと（1.4.0 で落ちる）・脚注のラベルの `$`・複数行の
    インライン数式・`$$x + y⏎$$`・情報文字列の `&` を整形が変えないこと（1.3.0 で落ちる）・`$$x + y⏎$$` の後ろの見出しが
    見出しのままでリンクも残ること（1.3.0 ＋ `math_dollars_block` で落ちる）・用語集の見出しを数式の有効と無効の両方で・
    通貨表記の `\$`・1 回では安定しない原稿でも `fmt` の結果が冪等なこと・変わり続ける原稿は整形しないこと。`CACHE_FORMAT_VERSION` を 36 に上げた
  - docs「コードと数式」の注意に `$` の書き換えを足した。CLAUDE.md の comrak の注意と dependency-update スキルを直した
  - 確認: テスト 1,252 件（5 件増）。スナップショットは変わらない。main（73f340d）の setoka と今の setoka で同じ原稿を
    ビルドし、docs と雛形のサイトの dist・`check --format json` がバイト単位で同じ。docs と雛形の原稿は `setoka fmt --check`
    が通る。ブラウザのテスト 8 本が通る（数式が KaTeX で描かれる）。1.x の仕様の変化は、CHANGELOG の例を集めたページを
    main と比べて確かめた（上の「非互換と注意に書く見込みのもの」）
  - PR #134 でマージした（12-13。71b2f28。レビュー 3 回分を反映）

### 112 minijinja 3 ✅

**概要**: minijinja を 2.24.0（Cargo.lock の版）から 3.x（11-28 の最新は 3.1.0）へ上げる。テーマのテンプレートと自前のフィルタ（`| url`・
`| url_js` など）を追随させ、`theme/` でテンプレートを上書きしている利用者に直す所を案内する。

- 現状: minijinja は凍結した選択。テンプレートは setoka-theme の `templates/`（`base.jinja` など）にあり、利用者は
  プロジェクトの `theme/` に同じ相対パスで置くとファイル単位で上書きできる。上書きしたテンプレートも同じ minijinja が
  読むので、構文やフィルタの動作が変わると、上書きしている利用者のサイトのビルドが失敗するか HTML が変わる。互換性の
  ページはデフォルトテーマの中身を約束の対象外にしているが、テンプレートの言語（minijinja）が変わることは書いていない
- やること: 2.24.0 から 3.1 までの変更点を読み、`setoka-render/src/templates.rs`（Environment・ローダ・自前のフィルタ）と
  テーマのテンプレートを追随させる。HTML が変わらないことをスナップショットで確かめる（自動エスケープの既定や `/` の
  エスケープが変わっていないか）。互換性のページ（`docs/content/reference/compatibility.md`）と「見た目の調整」に、
  テンプレートの言語の版が変わりうることと、上書きした利用者が直す所を書く
- 判断点: 非互換の伝え方（リリースノートだけか、docs にも書くか）/ HTML が変わったときに受け入れるか
- 非互換と注意: `theme/` で上書きしたテンプレートが、3 で変わった構文やフィルタを使っていれば動かなくなる（テンプレートの
  出力はキャッシュしないので、`CACHE_FORMAT_VERSION` は上げない）
- 工数: 小〜中
- 決定（12-13。応答が無かったので推奨案で仮決めし、同じ日にユーザが推奨案のまま確定した）
  - 非互換はリリースノートと docs の両方で伝える。変わる書き方はリリースノート（上の「非互換と注意に書く見込みのもの」）に
    挙げ、docs の「互換性と更新」の「約束しないもの」にテンプレートの言語（minijinja）の版を足し、「見た目の調整」に
    テンプレートが minijinja で書かれ版で結果が変わりうることを書く
  - HTML が変わったときの扱いは決めなくてよくなった（デフォルトテーマの HTML は変わらない）
- やったこと
  - Cargo.toml: minijinja `3`（3.1.0）。feature `loader` は 3 で無くなった（ローダの API は feature なしで使える）。
    serde が既定で無効になったので feature `serde` を付けた。依存の crate は 1 つ減る（memo-map）
  - `setoka-render` の `pipeline.rs`: テンプレートに渡す構造体（`SiteCtx`・`PageCtx`・`NavCtx`・`PagerCtx`・
    `BreadcrumbCtx`）を `minijinja::value::Serde` で包んだ（3 は `context!` が `Into<Value>` だけで変換する）。
    テンプレートとフィルタ（`| url`・`| url_js`）・ローダは変えていない。ローダは文字列を返すので、3 で既定になった
    自動の再読み込み（ローダが更新の確認を返したときだけ）は働かない
  - docs: 「互換性と更新」「見た目の調整」。CLAUDE.md のテーマの節に `Serde` で包むことを書いた
  - 確認: テスト 1,252 件（増減なし。スナップショットは変わらない）。main（6696547）の setoka と今の setoka で、docs・雛形の
    サイト・キャッシュの試験用のプロジェクトの dist と docs の `check --format json` がバイト単位で同じ。上書きした
    テンプレートで 3 で変わる書き方を main と比べた（上の「非互換と注意に書く見込みのもの」）。テンプレートの出力は
    キャッシュしないので `CACHE_FORMAT_VERSION` は上げない
  - PR #142 でマージした（12-13。3fe12ab。レビューの指摘 1 件 = 未定義の変数へのフィルタの変化を非互換と注意に足した）

### 113 汎用ライブラリの依存 ✅

**概要**: 公開している crate の依存を上げる。shikuwasa の saphyr / saphyr-parser を 0.4 に、jabara の notify を 9 にする
（shikuwasa の版しだいで amanatsu も）。setoka の出力は変えない見込み。

- 現状: shikuwasa は saphyr の上に、別名の展開の上限・同名キーの検出・位置のバイトへの換算・スカラーの解釈を足している
  （CLAUDE.md の「YAML の読み込み」）。saphyr の位置の数え方・`early_parse`・別名の扱いが 0.4 で変わると、これらの前提が
  崩れる。jabara は notify で監視し、イベントの種類で絞っている（Linux の inotify は開いた・読んだだけのイベントも
  届ける）。shikuwasa は saphyr の型を公開 API に出していない。jabara は公開のエラー `ServerError::Notify` が
  `notify::Error` を持つ（11-28 に確認）
- やること
  - shikuwasa の saphyr / saphyr-parser を 0.4 にし（Cargo.lock の 0.3.4 から）、shikuwasa のテスト・fuzz（fuzz.yml の
    shikuwasa の `parse` を手で 1 回）・setoka のスナップショットで読み方が変わらないことを確かめる。jabara の notify を
    9 にし、setoka-cli の結合テスト（`build --watch`・`dev`。test-cross で Windows・macOS でも動く）で監視が動くことを
    確かめる。shikuwasa と jabara の版を上げる
  - shikuwasa を 0.2.0 にするなら、ルートの Cargo.toml の `[workspace.dependencies]` の `shikuwasa` の `version` も
    同じ PR で `"0.2.0"` にする。shikuwasa の版だけを上げると、amanatsu が引き継ぐ `^0.1.0` の要求を path の 0.2.0 が
    満たせず、依存の解決（`cargo metadata` から）が失敗する（PR #116 のレビュー指摘。11-30 に一時コピーで再現した）。
    両方を上げれば、ci.yml の `cargo package`（shikuwasa と amanatsu を 1 つのコマンドで包む）は shikuwasa 0.2.0 が
    crates.io に無くても通る（同じく確かめた。amanatsu だけを `-p` で包むと失敗するので、publish は shikuwasa が先）。
    amanatsu の版も上げる。amanatsu は shikuwasa の型を公開 API に出していないが、公開の `render` と `check` は
    shikuwasa で YAML を読むので、shikuwasa の読み方の変化は、amanatsu が受け付ける入力と出力の HTML にそのまま出る
    （PR #116 の再レビューの指摘）。amanatsu のテストとスナップショットで、既存の YAML の入力の受け付けと出力の HTML が
    変わらないかを確かめてから版を決める（下の判断点）
  - shikuwasa を 0.1.1 にするなら、ワークスペースの `version = "0.1.0"` の指定のままで入り、amanatsu は変えない。ただし
    amanatsu 0.1.0 の利用者にも shikuwasa 0.1.1 が入るので、「動作が変わらない」は shikuwasa のテストだけでなく amanatsu の
    テストとスナップショットでも確かめる
- 判断点: shikuwasa の版（動作が変わらなければ 0.1.1、変わるなら 0.2.0。jabara は公開のエラーの型が変わるので 0.2.0）/
  shikuwasa を 0.2.0 にしたときの amanatsu の版（既存の YAML の入力の受け付けと出力の HTML が変わらなければ 0.1.1、
  変わるなら 0.2.0）/ saphyr 0.4 で読み方が変わったときに、shikuwasa で吸収するか、変わった読み方を受け入れるか
  （frontmatter のキーと値の読み方は互換性の約束の対象）
- 非互換と注意: なし（読み方を変えない見込み。変わるならマイナー版の今回で書く）→ 読み方が変わった（下の「やったこと」）
- 工数: 中
- 順序: 111 より先に行った（12-08。ユーザが決めた）。出力を変えない見込みで、111・112 と触る所が別のため。開いていた
  dependabot の #121・#122（saphyr・saphyr-parser を片方ずつ上げてコンパイルが通らない）と #123（notify 9）は、この
  Phase のマージ後に閉じた（12-12）
- 決定（12-08。ユーザが推奨案で決めた）
  - saphyr 0.4 の新しい読み方を受け入れる（YAML 1.2 の仕様どおりで、今まで読めていた値は下の 1 つの場合を除いて変わらない）
  - shikuwasa 0.2.0・amanatsu 0.2.0（受け付ける YAML が変わるので、計画の決め方に従う）・jabara 0.2.0
- やったこと
  - saphyr / saphyr-parser 0.3.4 → 0.4.1、notify 8.2.2 → 9.0.0。どちらもコードを変えずにコンパイルが通った
  - saphyr 0.4 で変わった読み方（上流の変更の一覧と、main の setoka との frontmatter の読み比べで確かめた）:
    - 今まで構文エラーだった書き方が読める: `:` の後のタブ（値の前のとき。`title:<タブ>x`）・フローの値の末尾の `-`
      （`[a -]`）・フローの明示のキーの後のタブ（`{?<タブ>x: 1}`）
    - ブロックスカラー（`|` / `>`）の位置が中身ではなく `|` / `>` を指す（libyaml と同じ）。値の型の誤りのエラーの
      位置が変わる（例: `order: |` で 3 行 3 列 → 2 行 8 列）
    - 末尾に改行の無い、字下げだけの行で終わるブロックスカラーに改行が 1 つ余分に付かなくなった（frontmatter は
      閉じの `---` の前に改行があるので当たらない。API 仕様のファイルでは起こり、`title: |` ならタイトルの末尾の改行が
      2 つから 1 つになる。PR #131 のレビューで確かめた。今まで読めていた値が変わるのはこの場合だけ）
    - それ以外の今まで読めていた frontmatter の値と、API 仕様の HTML（amanatsu のテストとスナップショット・docs の
      API 仕様のページ）は変わらない
  - `CACHE_FORMAT_VERSION` を 35 に上げた（PR #131 のレビュー指摘）。今まで構文エラーだった API 仕様のブロックは本文
    HTML がエラーボックスから描画に変わるが、本文のキャッシュは原稿のハッシュで照合するので、版を上げないと古い
    エラーボックスが `--force` まで残っていた（main の setoka でビルドした後に、この版で `--force` 無しでビルドして直った
    ことを確かめた）
  - jabara: 相対パスで監視すると、notify 9 はイベントのパスを相対のまま返すので、絶対パスの除外先（出力ディレクトリ）に
    当たらず再ビルドが連鎖していた（notify 8 の inotify はルートを絶対パスにしていた。PR #131 のレビュー指摘）。
    `..` を含むルート（`../site`）でも同じことが起きていた（2 回目の指摘。Unix の `std::path::absolute` は `..` を残す）。
    `..` を字句的に解いて登録すると、`..` の直前がシンボリックリンクのとき OS が解決するのと別のディレクトリを監視する
    （3 回目の指摘）ので、最後は次の形にした: `jabara::watch` は監視ルートを `std::path::absolute` の形のまま登録し
    （OS が解決するディレクトリを監視する。コールバックが受け取る変更パスもその形の絶対パスで、notify 8 と同じ）、
    除外先は書いた形のままの照合に加えて、監視ルートを `canonicalize` した形と除外先を解決した形（まだ無い除外先は
    既にある祖先までを `canonicalize` し、残りを字句的につなぐ）どうしでも照合する。登録するルートを `canonicalize`
    しないのは、Windows で `\\?\` の付いた形になり、setoka の glob の除外（`--root` を付けないときのルートは `\\?\` が
    付かない）が前方一致しなくなるため。テストを 4 件足した（相対パスのルート（Unix だけ）・`..` を含むルート・`..` の
    直前がシンボリックリンクのルート（Unix だけ）・`resolve`。監視の 3 件とも、直す前のコードで落ちることを確かめた）。
    監視ルートが入れ子（`work` と、リンクの `work/site-link`）のとき、最初に前方一致したルートだけで読み替えると登録の
    順で除外の結果が変わったので、変更パスを含むすべてのルートで読み替えた候補で照合し、隠しディレクトリはいちばん
    深いルートで見るようにした（4 回目の指摘。両方の登録の順で確かめるテストを足した。直す前の作りで落ちる）。
    ただし、書いた形の前方一致や親のルートから作った候補では、`/site/dist/../content/a.md` や、除外先の中のリンクが
    指す外の原稿まで除外していた（5 回目の指摘）。次に、変更パスを含むいちばん深い監視ルートを OS が解決したパスに
    相対パスをつないだ 1 つの形だけを、解決した除外先と比べる（準備していないときだけ書いた形で比べる）。この 2 つの
    場合を両方の登録の順で確かめるテストを足した（直す前の作りで落ちる）。ところが除外先そのものがリンク（`/project/dist` →
    `/external/output`）だと、イベントは `/project/dist/…` の形で届くので、解決した除外先に当たらなくなった（6 回目の
    指摘。5d67700 までは書いた形の前方一致で除いていた）。最後は、変更パスそのものを除外先と同じ `resolve`（既にある
    部分までを `canonicalize` し、まだ無い部分を字句的につなぐ）で解決して、解決した除外先と比べる。ルートの中の `..`・
    ルートのリンク・入れ子のルート・リンクの除外先・ルートの下のリンクが除外先の中を指す場合のどれも、実際の場所で
    比べられる。隠しディレクトリは、いちばん深いルートからの相対パスで見る。リンクの除外先のテストを足した（直す前の
    作りで落ちる）。除外先は、監視を始めたときに解決した形を使わず、照合のたびに今の状態で解決する（監視中に除外先が
    リンクとして作られると、始めたときの形では当たらない = 7 回目の指摘。リンクを付け替えると、始めたときの形では前の
    リンク先の原稿の変更まで捨てる = 8 回目の指摘。テストを 1 件ずつ足した。どちらも直す前の作りで落ちる）。
    setoka は正規化済みの絶対パスのルートを渡すので、setoka の動作は変わらない
  - shikuwasa のテスト: `title:<タブ>x` をエラーにすることを確かめていた 1 件を、まだエラーのままの書き方（`a:<タブ>- x`・
    タブの字下げ）に替え、新しい読み方（タブ・`[x -]`）とブロックスカラーの位置のテストを 2 件足した。`load.rs` の
    タブの文言のコメントと、docs の「本文の書き方」のタブの注意を直した
  - 版: shikuwasa・amanatsu・jabara を 0.2.0 にし、ワークスペースの `shikuwasa` の `version` も `"0.2.0"` にした
  - 確認: テスト 1,247 件（前より 11 件増）。スナップショットは変わらない（キャッシュの指紋の版だけ 35）。`cargo package` で
    shikuwasa・amanatsu・jabara を一緒に包める。main（d621602）の setoka と今の setoka で、docs（API 仕様のページを
    含む）と雛形のサイトの dist・`check --format json` がバイト単位で同じ。監視（notify 9）は setoka-cli の結合テスト
    （`build --watch`・`dev`）が通る（Windows・macOS は CI の test-cross）
  - PR #131 でマージした（12-12。32bf3bf。レビューの指摘はすべて反映した）。fuzz.yml の shikuwasa の `parse` は PR の
    ブランチで 1 回実行して成功した（run 48093586752）
  - 残り: publish（shikuwasa → amanatsu、jabara。ユーザ）

### 114 検索 ✅

**概要**: mikan の vaporetto を 0.7 にし（モデルを 0.7 の形式に差し替える）、mikan-wasm の wasm-bindgen を 0.2.130 にして、
検索 wasm を 1 回で作り直す。同じ作り直しで、mikan の `clippy.toml` の解消と `make_excerpt` のテスト（R10 の残り）も
行う。mikan は 0.4.0 にする。

- 現状: 下の「今後の候補」の「vaporetto 0.7 系への更新」と「mikan も書き込みの口の縛りに入れる」。vaporetto と
  wasm-bindgen は dependabot の ignore にある。wasm-bindgen は wasm-bindgen-cli と完全に同じ版が要る
  （`scripts/build-search-wasm.sh`）。mikan の src を変えると、wasm の入力のハッシュ（`wasm-inputs.sha256`）が変わる
- やること
  - `scripts/vendor-vaporetto-model.sh` の取得元を vaporetto 本体の v0.7.0 のリリースに添付されたモデルに替え、SHA-256 を
    差し替える。vaporetto と vaporetto_rules を同じ版にし、`dependabot.yml` の vaporetto の ignore を外す
  - wasm-bindgen を 0.2.130 にし、wasm-bindgen-cli も同じ版にする（`vendor-update` スキル）。wasm-bindgen の ignore は
    残す（版の完全一致が要るのは変わらない）
  - mikan の `lib.rs` に `#![cfg_attr(test, allow(clippy::disallowed_methods))]` を足して `crates/mikan/clippy.toml` を消す
  - `make_excerpt`（135 行）の窓を選ぶ処理を出し、総当たりの参照実装と比べるテストを書く
  - 検索 wasm と第三者のライセンスの通知を作り直す（`scripts/third-party-licenses.sh`）
  - 作り直す前に、検索 wasm に入る crate の版を `cargo update` で上げる（dependabot の #137 = serde・serde_derive 1.0.230 は
    wasm の作り直しが要るので、12-13 に閉じてここに回した）
  - 分かち書きが変わらないことを `setoka search` とキャッシュの指紋で確かめる。変わったら `CACHE_FORMAT_VERSION` を上げる。
    索引の `FORMAT_VERSION` は上げない
  - `search.dictionary` の利用者の移行（PR #116 のレビュー指摘）: setoka は `search.dictionary` で指定したモデルをそのまま
    読み（`setoka-index` の `builder.rs`）、dist にも写すので、0.6 の形式のモデルを指定しているサイトは、上げた後に検索の
    索引を作れずビルドが失敗する。0.7 の形式への変換（上流の `convert_bincode_model` で変換できるかを確かめる）か
    差し替えの手順を、docs の設定のページ（`dictionary` の行。今は「vaporetto のモデル形式」とだけ書いてある）と
    リリースノートに書く。`search.dictionary` を指定したビルドを検証に足す（0.7 の形式のモデルで通ること・0.6 の形式の
    モデルで設定のキーとファイルを示すエラーになること）
- 判断点: モデルの取得元（vaporetto 本体のリリース / ほかの配布元）/ 分かち書きが変わったときの扱い（受け入れるか、
  0.6 の形式のモデルを変換して同じ分かち書きを保つか）/ 古い検索 wasm が残る読者への対策を入れるか /
  `search.dictionary` の古い形式のモデルを読めないときのエラーで、変換の手順を案内するか
- 非互換と注意: 読者のブラウザに古い検索 wasm が残っていると、新しいモデルを読めず、HTTP のキャッシュが切れるまで
  検索が止まる / `search.dictionary` で 0.6 の形式のモデルを指定しているサイトは、0.7 の形式に変換するか差し替えるまで
  ビルドが失敗する / mikan 0.4.0 はモデルの形式が変わる（mikan に自分でモデルを渡している利用者は 0.7 の形式に替える）
- 工数: 中
- 調べた結果（12-13）
  - 0.7 の形式の `bccwj-suw_c1.0` は vaporetto 本体の v0.7.0 のリリースに添付されている（上流が vaporetto-models v0.5.0 の同じ
    モデルを `convert_bincode_model` で変換したもの。ライセンスは同じ MIT OR Apache-2.0 で、ライセンス文もバイト単位で同じ）。
    モデルの保存形式は bincode から postcard に変わり、先頭の印が `VaporettoTokenizer 0.5.0` から `0.7.0` になった
  - 分かち書きは変わらない: main（6f87a8e）と比べ、docs の索引のシャード・`terms.fst` が同じで、`setoka search` の 15 語
    （誤字を含む）の結果も同じ。キャッシュの指紋も変わらないので `CACHE_FORMAT_VERSION` は上げない（モデルの SHA-256 が
    環境のキーに入っているので、検索のキャッシュは自動で作り直される）
  - vaporetto 0.7・wasm-bindgen 0.2.130 で mikan のコードは変えずにコンパイルできた
- 決定（12-13。応答が無かったので推奨案で仮決めし、同じ日にユーザが確定した。古い wasm の項はユーザの判断で書き直した）
  - モデルの取得元は vaporetto 本体の v0.7.0 のリリース
  - 分かち書きが変わったときの扱いは決めなくてよくなった（変わらない）
  - 古い検索 wasm が残る読者への対策は入れず、リリースノートにも書かない（12-13 にユーザが確定。公開しているが、当面の
    利用者はユーザだけなので考えなくてよい）
  - `search.dictionary` の旧形式のモデルは、設定のキー・ファイル名・変換の手順を示すエラーにする
- やったこと
  - Cargo.toml: vaporetto・vaporetto_rules 0.7、wasm-bindgen =0.2.130（wasm-bindgen-cli も 0.2.130）。検索 wasm に入る serde・
    serde_derive 1.0.230 と sha2 0.11.3 も上げた（dependabot の #137・#141 の分）。`cargo update` は全体には掛けず、この 3 組に
    絞った。依存の crate は postcard・cobs・embedded-io が増え、bincode・unty・virtue などが抜け、daachorse が 1 から 5 になる
  - `scripts/vendor-vaporetto-model.sh` の取得元を vaporetto 本体のリリースに替え、モデルを差し替えた（`crates/mikan/assets/model/`
    の README に記録）。`dependabot.yml` の vaporetto の ignore を外した
  - mikan: `lib.rs` に `#![cfg_attr(test, allow(clippy::disallowed_methods))]` を足して `crates/mikan/clippy.toml` を消した
    （ワークスペースの書き込みの口の縛りに入る）。`make_excerpt` から窓を選ぶ処理を `choose_window_start` に出し、総当たりの
    参照実装と 5,000 通りの入力で比べるテストを書いた（同数のときの選び方を変えると落ちる）。旧形式のモデルを見分けて
    `FormatError::LegacyModel` を返し、形式だけを確かめる `Tokenizer::check_zstd_model_bytes` を足した（今の形式の印だけを通し、
    ほかの印は `FormatError::Model`。旧形式だけを拒んでいたので、索引するページが無いと読めないモデルを dist へ写していた =
    PR #144 のレビュー指摘）。版は 0.4.0
  - setoka-index: `search.dictionary` のモデルの形式を索引の組み立ての最初に必ず確かめる（キャッシュがすべて当たるとトークナイザを
    作らないので、確かめないと読めないモデルを dist へ写していた）。旧形式は `search.dictionary`・ファイル名・変換の手順を示す
    エラー、ほかの読めないモデルは設定のキーとファイル名を示すエラー（どちらも終了コード 2）。v0.22 の setoka で作った索引の
    キャッシュが当たる場合に、確かめないと旧形式のモデルを dist へ写すことを手で確かめた。`setoka search` で v0.22 までの dist
    （旧形式のモデル）を読んだときは、モデルの変換ではなく `setoka build` での作り直しを案内する
  - 検索 wasm と第三者のライセンスの通知を作り直した（`scripts/build-search-wasm.sh`）
  - docs「設定」の `search.dictionary` に形式と変換の手順を書いた。CLAUDE.md・mikan の README・publish-crate と
    vendor-update スキル・`third-party-licenses.sh` の記述を直した
  - テスト: 窓の選び方の参照実装との比較・旧形式のモデルの見分け（mikan）・`search.dictionary` の 0.7 の形式で通り旧形式で
    エラーになること（setoka-cli）・旧形式のモデルの dist で作り直しを案内すること（setoka-index）。テスト 1,256 件（4 件増）
  - 確認: `build-search-wasm.sh --check`・`third-party-licenses.sh check`・`cargo deny check`・wasm32 の check が通る。ブラウザの
    テスト 8 本が新しい wasm とモデルで通る（検索を含む）。main（6f87a8e）と今の setoka で同じ原稿をビルドし、docs と雛形の
    サイトの dist の差分は `_search/` の `manifest.json`・`model.zst`・`search.js`・`search_bg.wasm`・`THIRD-PARTY-LICENSES.txt`
    だけ（HTML・索引のシャード・`terms.fst`・fragment は同じ）。mikan の fuzz の lockfile は git の管理外なので CI が解き直す
    （開発コンテナには C++ のコンパイラが無く、fuzz のビルドはここでは確かめていない）
  - PR #144 でマージした（12-13。01a6c7a。レビューの指摘 1 件 = モデルの形式の確認を 0.7 の印だけにした）。fuzz.yml は
    PR のブランチで実行して 6 対象とも成功した（run 49064460803）。dependabot の #141 は 12-13 に閉じた
  - 残り: mikan 0.4.0 の publish（ユーザ）

### 115 図と数式 ✅

**概要**: 同梱の mermaid を 12 系（11-28 の最新は 12.4.0）、KaTeX を 0.19 系（同じく 0.19.1）へ上げる。ブラウザの
テスト（`tests/browser/`）と vendor の勧告の除外を見直す。図と数式の見た目が変わるので、ユーザがブラウザで確かめる。

- 現状: 下の「今後の候補」の「mermaid 12 系への更新」（11-17 に確かめたこと: 既定のレイアウトが ELK・gzip 後で約 500 kB
  増える・Safari 17.4 以降・tiny 版の制限・同梱の elkjs のライセンス）。KaTeX は数式のクライアント描画に使う
- やること: `scripts/vendor-mermaid.sh` / `scripts/vendor-katex.sh` で差し替え、第三者のライセンスの通知を作り直す
  （通常版なら elkjs の「EPL-2.0 OR GPL-3.0-or-later」が入る）。`scripts/vendor-advisories.sh` の除外 10 件を外して照合
  し直す。`mermaid-init.js` の初期化（`layout`・`look`）と配色の追従を確かめる。ブラウザのテストの Mermaid（雛形の
  「記法の例」の 9 つ）と KaTeX（3 つ）を通す
- 判断点: 12 の通常版 / tiny 版 / 11 のまま / 見た目を tankan の SSR の図とそろえるか（`layout: dagre`・`look: classic`
  で前の見た目を保つか）/ KaTeX 0.19 で数式の見た目が変わったときに受け入れるか
- 非互換と注意: 図と数式の見た目の変化 / mermaid 12 の必要なブラウザ（Safari 17.4 以降）/ `mermaid.min.js` の大きさ /
  テーマの `mermaid-init.js` を上書きしている利用者
- 工数: 中
- 調べた結果（12-13。最新は mermaid 12.4.1・KaTeX 0.19.1）
  - mermaid の大きさ（gzip 後）: 11.17.2 は約 0.98 MB、12.4.1 の通常版は約 1.66 MB、tiny 版は約 0.83 MB。tiny 版は mindmap・
    architecture・図の中の数式を描けず、雛形の「記法の例」の mindmap が client 描画で壊れる
  - 12.4.1 に入っている版: DOMPurify 3.4.17・js-yaml 4.3.2・KaTeX 0.18.11・elkjs 0.12.0（EPL-2.0 OR GPL-3.0-or-later）
  - 12 は図ごとの既定が変わった: レイアウトが ELK・見た目が新しいもの（`look: "neo"`）・ラベルの折り返し幅が 200 から 120・
    箱の最小幅 120
  - KaTeX 0.19 の非互換は、フォントに無い文字の警告を strict の仕組みで出すようになったことだけ
- 決定（12-13。ユーザが推奨案で決めた）
  - mermaid は 12 の通常版（12.4.1）
  - 見た目は 11 までのものを保つ（tankan の SSR の図ともそろえる）
  - KaTeX は 0.19.1 に上げる
  - mindmap は 12 の木の形のままにする（12-13。11 の放射状に戻すには mindmap だけ別に描き分ける処理が要る。tankan の SSR の
    mindmap は左右に枝が伸びる形で、もともと 11 とも違う。ユーザが推奨案で決めた）
- やったこと
  - `scripts/vendor-mermaid.sh`・`scripts/vendor-katex.sh` の版と SHA-256 を替えて差し替え、第三者のライセンスの通知を作り直した。
    mermaid の通知の各パッケージの行に、ソースの入手先（package.json の repository）を足した（elkjs の EPL-2.0 は、コンパイルした
    形で配るときにソースの入手先を知らせることを求める）
  - `scripts/vendor-advisories.sh` の除外 10 件をすべて外して照合し直した。12.4.1 に当てはまるのは、中に入っている DOMPurify 3.4.17 の
    SAFE_FOR_TEMPLATES の 2 件（修正は 3.4.18）だけで、mermaid も setoka もこのオプションを渡していないことを 12.4.1 の中で確かめて
    除外に残した（11 の除外 8 件は外れた）
  - テーマの `mermaid-init.js`: `layout: "dagre"`・`look: "classic"`、flowchart の折り返し幅 200・最小幅 0、state の最小幅 0 を
    指定した。雛形の「記法の例」の 9 つの図を 11 と撮り比べ、flowchart・sequence・gantt・ER・state・pie はピクセル単位で同じ、
    class と timeline は文字の描き方のわずかな違いだけ。mindmap は全体の layout に従って放射状から木の形になる（図ごとの
    `layoutAlgorithm` では戻らなかった）。コンソールのエラーと警告は無い
  - docs「図」の mermaid.min.js の大きさと必要なブラウザ、vendor の記録（`static/vendor/README.md`）、vendor-update スキルを直した
  - 確認: テスト 1,256 件・ブラウザのテスト 8 本（client 描画の Mermaid 9 つと KaTeX 3 つ）が通る。`vendor-advisories.sh`・
    `third-party-licenses.sh check` が通る
  - PR #146 でマージした（12-13。e146c61。レビューの指摘 1 件 = 編集で外れた script の実行権限を戻した）。ブラウザでの見た目は、
    PR #146 のレビュー（Chromium で図 9 つ・ダークモードの切り替え・KaTeX 3 つ・コンソールのエラーなし）とブラウザのテストで
    確かめ、12-13 にユーザが ✅ にした

</details>

<details>
<summary>完了済み: v0.22（Phase 100〜107）の内訳</summary>

テーマは「**単独で使える機能を crate に切り出し、検証の穴を埋める**」（8 つの Phase）。11-17 に策定した。ユーザが
「setoka-* の中で単独で使える機能は、名前を変えて出したい」と言い、調べた候補 4 つ（API 仕様の HTML 化・日本語の
表記ゆれの検査・開発サーバ・出力先への安全な書き込み）をすべて選び、YAML の読み込みを足した 5 つの crate を
切り出した。v0.22 は切り出しを中心にし（ユーザが決めた）、依存の追随とコードの整理は v0.23 の予定にした。
5 つの crate は 11-23 に crates.io へ公開した。リリース判定はすべて満たし（setoka の出力は v0.21.0 と同じ）、
v0.22.0 は 11-27 にリリースした。以下は計画と各 Phase の記録を、「現在」の節からそのまま移したもの。

### v0.22 の方針

setoka の中の、ほかのツールでも使える機能を、tankan・mikan・kabosu と同じく setoka のほかの crate に依存しない
汎用ライブラリとして切り出し、crates.io へ出す。setoka はそれらを使う側になる。切り出しは内部の構造を
大きく動かすので、先にテストの穴（ブラウザ側・watch）を埋めてから行い、最後に docs ゲートを 1 つにまとめる。

以下は策定の詳細。

- 動機
  - 11-17 のユーザの要望。setoka-* を調べると、単独で使える機能が 5 つ見つかった（下の「現状の確認」）
  - v0.21 では、ブラウザでの確認をユーザに頼んだ。ブラウザ側と watch の自動の確認が無い（10-07 見直しの E6・E3）
  - ci.yml と verify スキルに docs ゲートを二重に書いている（10-07 見直しの F6）
- ゴール: 5 つの crate（shikuwasa・amanatsu・hebesu・jabara・kunenbo）が `crates/` にあり、setoka の
  ほかの crate に依存せず、`cargo package` が通る。setoka はそれらを使い、出力は切り出しの前と変わらない。
  ブラウザ側のスモークテストと watch の再ビルドの e2e が CI にある。docs ゲートが 1 か所にまとまっている
- 名前（11-17。ユーザが提案の組み合わせで決めた。どれも柑橘で、crates.io は空き・GitHub で同名の目立つ
  リポジトリは無い）

  | crate | 機能 | 切り出し元 |
  | --- | --- | --- |
  | shikuwasa（シークヮーサー） | YAML の安全な読み込み（別名の展開の上限・同じ名前のキーの検出・位置の換算・YAML 1.1 寄りのスカラーの解釈） | setoka-core の `yaml.rs` |
  | amanatsu（甘夏） | OpenAPI 3.x / Swagger 2.0 / JSON Schema を JS なしの静的 HTML にする | setoka-render の `apispec` |
  | hebesu（へべす） | 日本語の表記ゆれの検査（全角英数・半角カナ・長音符のゆれ・用語辞書）と自動修正 | setoka-core の `lint.rs` の一部 |
  | jabara（じゃばら） | 開発サーバ（静的ファイルの配信・ライブリロード・ファイルの監視・Host / Origin の検査・リンクの遮断） | setoka-server |
  | kunenbo（九年母） | 出力先への安全な書き込み（ルートの外・シンボリックリンクの検査・変わったときだけ書く・残ったファイルの掃除） | setoka-core の `output.rs` |

- 変わるもの: ワークスペースの crate の構成（5 つ増え、setoka-server は jabara に置き換わる）と依存の向き
  （CLAUDE.md の図）・CI（package の検査・ブラウザのテストのジョブ・e2e）・`publish-crate` スキル・
  第三者のライセンスの記録（新しい crate は自分の crate なので第三者ではない）。setoka の出力は変えない
  （スナップショットとキャッシュの指紋で確かめる）。`CACHE_FORMAT_VERSION` と MSRV は据え置く見込み
- Phase は「100 ブラウザ側の自動の確認 → 101 大事な経路のテスト → 102 shikuwasa → 103 amanatsu →
  104 hebesu → 105 jabara → 106 kunenbo → 107 docs ゲートの一本化と dogfooding」の順
  - 100・101 を先頭にするのは、切り出しで動かす経路（`fmt` / `lint --fix`・dev / preview・watch・検索の
    ブラウザ側）にテストが無いため
  - 102 を 103 より前に置くのは、amanatsu が shikuwasa を使うため（setoka-core の frontmatter も shikuwasa を使う）
  - 106 で、10-12 レビューの R8（出力先と原稿への書き込み口を clippy の `disallowed-methods` で縛る）も行う
  - 依存の PR #90（dependabot。saphyr 0.3.4 など 5 つ）は計画に入れず、着手の前に `dependency-update`
    スキルで片付ける（改名で Cargo.lock の crate 名が変わったので作り直しが要る。saphyr は shikuwasa の依存になる）
  - 着手時に判断点を決めてから実装する。応答が無いまま推奨案で進めた判断点は「仮決め」と PR と ROADMAP に書く
- 各 crate に共通する決めごと（tankan・mikan・kabosu にそろえる。着手時に変えてもよい）
  - `crates/<名前>/` に置き、setoka のほかの crate に依存しない。版はワークスペースと独立（0.1.0 から）。
    README は日本語、crates.io の description は英語。MSRV はワークスペースと同じ
  - 名前は柑橘のまま（11-17。ユーザが決めた）。名前だけでは用途が分からないので、crates.io の
    description・keywords・categories と README の 1 行目で用途を伝える（tankan・mikan・kabosu と同じ）
  - crates.io への公開は setoka のリリースと非同期で、ユーザが `publish-crate` スキルで行う（`cargo login` が要る）
  - ci.yml の「package」の検査（`LICENSE-MIT` / `LICENSE-APACHE` の同梱など）の対象に足す
- 入れないもの（v0.23 の予定にして候補に戻した）: vaporetto 0.7・mermaid の版・client 描画の Mermaid の書き間違いの
  検査・10-12 レビューの R6（本文の組み立て）・R7（合成ページの型）・R10 の残り・10-07 見直しの E4・E5・
  10-04 見直しの「同じ処理が 2 か所にある」。書き手の機能（非破壊 `init`・PR 検証 CI の雛形・Admonition の
  ラベル）・長い関数・性能・E1・F2・F3・F5・F8 なども候補に残す
- **リリース判定**（すべて満たしたらリリースする。どれもタグの前に確かめられる。「延期可」のものを v0.23 へ
  移したら、その行は判定から外してリリースノートに書く）
  - CI にブラウザ側のスモークテストのジョブがあり、通っている（100）
  - CI に watch の再ビルド（原稿を編集すると作り直す）と、dev / preview の HTTP の確認がある（101。
    setoka-cli の結合テストで、Windows・macOS でも動く。ci.yml のシェルの e2e を Windows へ移すのは延期可）
  - 5 つの crate が setoka のほかの crate に依存せず、それぞれの `cargo package` が CI で通る（102〜106）
  - setoka の出力が切り出しの前と変わらない（スナップショット・キャッシュの指紋・docs の dist）（102〜106）
  - clippy の `disallowed-methods` で、出力先と原稿への書き込みを kunenbo と `rewrite_source` の口に縛っている（106）
  - ci.yml と verify スキルが同じ docs ゲートのスクリプトを呼ぶ（107）
  - CLAUDE.md の依存の向きの図と `publish-crate` スキルが 5 つの crate を含む（107）
  - 仮決めのままの判断点が無い（残すならリリースノートに書く）
  - crates.io への公開は判定に入れない（setoka のリリースと非同期。setoka はワークスペースの path で使う）
- **非互換と注意に書く見込みのもの**: setoka の利用者から見た変化は無い見込み（出力が変わらないことを確かめる）。
  切り出しで文言・診断・HTML が変わったら書く。新しい crate はそれぞれの README と版で知らせる
- **ユーザの作業**

  | 作業 | Phase | 時期 |
  | --- | --- | --- |
  | テーマと範囲（切り出し中心）を計画の PR で確かめる。普段使っていて困っていることがあれば伝える | — | 計画の PR のレビュー |
  | 各 Phase の判断点を決める | 100〜107 | 着手時 |
  | 5 つの crate を crates.io へ publish する（`publish-crate` スキル） | 102〜106 | それぞれのマージ後（まとめてもよい） |

- **時間が足りなければ v0.23 へ移すもの**: 101 の ci.yml のシェルの e2e を Windows でも動かすこと（11-23 に
  延期を確定。Windows では結合テストが動く）/ 104 の CLI（hebesu を単独の
  コマンドとして出す部分。11-23 に延期を決めた）。100〜103・105〜107 と 104 のライブラリの部分は移さない

### 現状の確認（11-17）

- 切り出す機能（行数は 11-17）
  - YAML の読み込み: setoka-core の `yaml.rs`（707 行）。依存は saphyr と saphyr-parser だけ。frontmatter・
    未知キーの lint・API 仕様が使う
  - API 仕様の HTML 化: setoka-render の `apispec/render.rs`（1,927 行）と `apispec/mod.rs`（104 行）・
    `speccheck.rs`（180 行。setoka の診断に変える側）。setoka 側で使っているのは `highlight::escape_html` と
    `setoka_core::yaml::to_json` だけ。出力の文言は日本語（日本語を含む文字列が 70 か所）で、見た目は
    setoka のテーマの CSS（`api-spec` などのクラス）に頼る。外部の参照は `SpecFiles` の trait で読む
  - 日本語の表記ゆれの検査: setoka-core の `lint.rs`（1,324 行）の一部（`check_char_classes`・
    `check_katakana_choon`・`check_terms`・`apply_fixes` など）。`Page`・`Diagnostic`・Markdown の構文木に
    結びついていて、文字列を受ける関数として作り直す必要がある
  - 開発サーバ: setoka-server（1,623 行）。依存は axum・notify・tokio・tower-http だけで、setoka のほかの
    crate に依存していない
  - 出力先への書き込み: setoka-core の `output.rs`（1,184 行）。依存は std と same-file。ただし出力の記録
    （`OutputTracker`）は setoka の生成物の種類（`OutputKind` の `Site(SiteOutput)`）を持つ
- 検証
  - ブラウザ側の自動のテストは無い（テーマの JS は `crates/setoka-theme/assets/static/js/` の 13 ファイル）。
    docs は `backend = "ssr"` で、CI は docs の dist が `mermaid.min.js` を読むと落とすので、client 描画の図は
    docs では確かめられない（雛形は既定の client 描画）
  - ci.yml の watch の e2e は「何もしなければ再ビルドしない」側だけで、「編集すると作り直す」側が無い
  - ci.yml の `grep -q` は 198 個で、verify スキルにはそのうち 82 個を手で写している
- 依存の PR #90（11-15。saphyr 0.3.4・saphyr-parser 0.3.4・notify 8.2.2・toml 1.2.1・rust-embed 8.14.0）が
  開いたまま。作られた後に改名（PR #91）で Cargo.lock の crate 名が変わった

### 100 ブラウザ側の自動の確認 ✅

**概要**: docs サイトと雛形から作ったサイトの dist に対するブラウザのスモークテストを CI に足す（10-07
見直しの E6）。検索・配色の切替と保存・サイドバーの位置・キーボード操作・client 描画の図を、実際の
ブラウザで確かめる。

- 現状: 上の「現状の確認」の「検証」。v0.18 の Phase 80 と v0.21 の Phase 94 の確認は人手だった
- やること: `setoka preview` で docs の dist と、`setoka new` で作ったサイトの dist を配信し、ヘッドレスの
  ブラウザで 5〜10 本のスモークテストを動かすジョブを ci.yml に足す（client 描画の図と KaTeX は雛形の
  サイトで見る）。Node は CI のジョブの中だけで使い、リポジトリの依存にはしない
- 判断点: 使う道具（Playwright か、ほかのもの）と、テストのファイルの置き場 / 何を確かめるか / ジョブを
  PR ごとに動かすか
- 非互換と注意: なし（CI だけ）
- 決定（11-18 に判断点への応答が無かったので推奨案で仮決めし、11-23 にユーザがそのまま確定した）
  - 道具は Playwright（@playwright/test 1.65.1。CI では Chromium だけを入れる）
  - 版は `tests/browser/package.json` の完全一致の指定で固定し、dependabot の npm で上げる。開発コンテナに
    Node が無く package-lock.json を作れないので、lock は置かない（@playwright/test が依存する playwright・
    playwright-core も完全一致で指定されている）。11-19 にコンテナへ Node を入れたので、lock は下のとおり
    決め直した
  - CI では PR ごとに動かす（ci.yml の `browser` ジョブ）
- 決定（11-19）: 手元でも動かす。開発コンテナに Node 26（26.13.1。LTS）を入れ、CI の `browser` ジョブも
  26 にそろえる。Playwright のブラウザ（Chromium）はイメージに焼かず、使うときに入れる
- 決定（11-19）: `tests/browser/package-lock.json` を置き、CI と手順は `npm ci` にする（3 つのパッケージの
  sha512 を照合してから入れる。Dockerfile のハッシュ照合・actions の SHA 固定と同じ扱い）
- やったこと
  - `tests/browser/`（`package.json`・`playwright.config.mjs`・`smoke.spec.mjs`・`README.md`）。テストは 8 本:
    docs サイトでヘッダーの検索欄・検索結果のページ・`/` キー・配色の切替（OS の設定 → ダーク → ライト →
    OS の設定）と再読み込み後の保存・サイドバーの位置の維持、雛形から作ったサイトで client 描画の Mermaid
    （「記法の例」の 9 つ）・KaTeX（3 つ）・コピーボタン。捕まえられなかった JS の例外が無いことも見る
  - ci.yml に `browser` ジョブ（docs と雛形のサイトをビルドし、`setoka preview` で配信して Playwright を
    動かす。失敗したら画面とトレースを artifact に残す）。`.github/dependabot.yml` に npm、`.gitignore` に
    テストの依存と結果を足した。verify スキルに手順 8、CLAUDE.md に注意を足した
  - テストが前提にする HTML（要素の id とクラス・数式と図の数・検索結果のページ）は、手元でビルドした dist で
    確かめた。ci.yml と dependabot.yml の YAML の構文は setoka の YAML の読み込みで確かめた
  - PR #99 でマージした（11-19。d887317）。CI の `browser` ジョブで 8 本とも通った（Node 22 での最初の実行）
  - 別の PR で、開発コンテナ（`.devcontainer/Dockerfile`）に Node 26 を入れた（版の固定＋nodejs.org の
    `SHASUMS256.txt` の sha256 と照合）。container.yml で `node --version`・`npm --version` を確かめる。ci.yml の
    `node-version` も 26（PR #101。CI の `browser` ジョブは Node 26 でも 8 本とも通った）
  - apple container でイメージを作り直し、コンテナ内で `npx playwright install --with-deps chromium` からテストまで
    動かして 8 本とも通った（11-19。ユーザが確認）。そのとき `npm install` で作った `package-lock.json` を置き、
    ci.yml・`tests/browser/README.md`・CLAUDE.md を `npm ci` にした
- 工数: 中

### 101 大事な経路のテスト ✅

**概要**: 切り出しで動かす経路にテストを足す（10-07 見直しの E3、10-12 レビューの R10 の一部）。watch の
再ビルド・dev / preview の HTTP・`lint --fix` と `--drafts`。

- 現状: 上の「現状の確認」の「検証」。cli の run 関数（check・lint・search・dev・llms）にテストが無い（R10）
- やること: ci.yml の e2e に「原稿を編集すると作り直す」watch の確認と、dev / preview で取ったページの確認を
  足す。`lint --fix` の収束のループを純関数に出してテストする。Windows でも CLI の e2e を動かすか（延期可）
- 判断点: watch の確認を e2e（シェル）にするか Rust のテストにするか / Windows の CLI の e2e を入れるか
- 非互換と注意: なし
- 決定（11-21 に判断点への応答が無かったので推奨案で仮決めし、11-23 にユーザがそのまま確定した）
  - watch・dev / preview の HTTP・`lint --fix`・`--drafts` の確認は Rust の結合テスト（`crates/setoka-cli/tests/`）に
    する。ビルドした setoka を子プロセスで動かし、HTTP は std の `TcpStream` で取る（deny.toml が HTTP クライアントを
    禁止している）。`cargo test` に入るので、CI の test-cross で Windows・macOS でも動き、verify スキルへ手で写す
    必要もない
  - Windows で確かめるのはこの結合テストだけにする。ci.yml のシェルの e2e を Windows へ移すのは v0.23 へ延期する。
    watch のテストが macOS・Windows で不安定なら、やり直しで隠さず Linux だけに限って、ここに記録する
  - R10 の run 関数のテストは、check・lint・search・llms を 1 本ずつ（終了コードと出力の要点）。dev は watch の
    テストで見る。ci.yml の e2e は移さない
- やったこと
  - `lint --fix` の収束のループを `fix_until_stable`（`commands/lint.rs`）に出した。原稿の読み込み・診断・書き込みは
    引数で受け、テストで差し替える。テスト 6 本（1 回で止まる・連鎖を読み直して直す・上限で止める・適用 0 件と
    同じ結果では書かない・修正の無い診断では書かない・合成した用語集のページには書かない）。上限に達したときの
    動き（残りを違反として報告する）は変えない
  - 結合テスト `tests/commands.rs`（5 本）: check の終了コード 0 / 1 / 2・lint の検出と `--fix` と 2 回目は書かない
    （mtime）・search の結果と索引が無いときの 2・llms が dist 無しで出す・`build --drafts` で出た draft のページが
    次の通常のビルドで消える
  - 結合テスト `tests/serve.rs`（3 本）: `build --watch` と `dev` は原稿を編集すると dist を作り直す（dev は配信する
    ページも新しくなる）・dev のページにライブリロードの script がある・preview は dist を配信し、無いページは 404・
    preview のページにはライブリロードもオートリフレッシュも無い
  - ci.yml の「何もしなければ作り直さない」の確認（Linux）はそのまま残した
  - `cargo test` が結合テストのために `target/debug/setoka` を作り直すようになったので、CLAUDE.md と verify スキルの
    「更新しない」を直した。verify スキルのテストの手順は、TCP で待ち受ける `tests/serve.rs` をサンドボックスの外で
    動かすように分けた
  - PR #103 でマージした（11-21。c7e3e3c）。結合テストは CI の test-cross で macOS・Windows とも最初の実行から
    通った（watch のテストを Linux だけに限る必要は無かった）
  - レビュー指摘 2 件（1b00c69）: 起動の判定に、プロジェクトごとの目印を書いたページ（`/marker/`）を使う（空きを
    調べてから子プロセスがバインドするまでの間に、ほかのテストのサーバが同じポートで答えても起動と判断しない）。
    verify スキルの手順で、ローカルにサーバを立てる `commands/extlink.rs` の 3 本を含む `--bins` を
    サンドボックスの外の側へ移した
- 工数: 中

### 102 shikuwasa（YAML の安全な読み込み） ✅

**概要**: setoka-core の `yaml.rs` を crate shikuwasa に切り出す。setoka-core（frontmatter・未知キーの lint）と
103 の amanatsu が使う。

- 現状: 上の「現状の確認」の「切り出す機能」。CLAUDE.md の「YAML の読み込み」の注意（saphyr の位置は文字数・
  別名の展開を数えない・`early_parse` 無効だとキーをスタイル込みで比べる）は、この実装が受け持っている
- やること: crate を作り、setoka-core から使う。公開する API（読み込み・JSON への変換・位置・エラー）を決める。
  CLAUDE.md の「YAML の読み込み」の節を shikuwasa を指すように直す。fuzz の対象に足すか決める
- 判断点: 公開 API の形（`serde_json::Value` を返す関数を入れるか＝serde_json に依存するか）/ fuzz の対象に足すか
- 非互換と注意: なし（frontmatter の読み方は変えない）。ただし CR だけで改行した API 仕様（openapi / jsonschema の
  YAML。`file:` の参照先も）では、パースのエラーの行と列が正しくなる（不具合の修正。以前は LF だけを数えて 1 行目を
  指していた。PR #108 のレビュー指摘）。CR だけで改行した Markdown の原稿は comrak が frontmatter として切り出さない
  （YAML の部分は本文として出る）ので、この修正では変わらない
- 決定（11-22。ユーザが推奨案で決めた）
  - 読んだ木は自前の型で返す（`Node`・`Kind`・`Scalar`・`Style`・`Tag`・`ScalarValue`。位置はバイトに直した
    `offset`）。saphyr の型は公開しない（saphyr を上げても shikuwasa の API は変わらない）
  - `to_json`（`serde_json::Value` へ写す）は既定で無効の feature `json` に入れる（serde_json の `preserve_order`）。
    使わない人の依存は saphyr と saphyr-parser だけ
  - エラーの文言は日本語のまま（tankan と同じ。README に書いた）
  - fuzz の対象に足す（`crates/shikuwasa/fuzz` の `parse`）
- やったこと
  - `crates/shikuwasa/`（0.1.0。`lib.rs`・`load.rs`・`scalar.rs`・`tests.rs`・README・LICENSE 2 つ）。中身は setoka-core の
    `yaml.rs` を移したもの（別名の展開の上限・同名のキー・コアタグ・スカラーの解釈・日本語の文言）に、自前の木への
    変換を足した。位置の変換は ASCII だけなら文字数のまま、ほかは文字の開始バイトの表を 1 回だけ作る（ノードごとに
    数え直さない）
  - setoka-core の `yaml.rs` を消し、frontmatter（`frontmatter.rs`）と frontmatter のエラーの位置（`markdown/mod.rs`）を
    shikuwasa に、setoka-render の API 仕様の読み込みを `shikuwasa::to_json` にした。setoka-core の依存から saphyr と
    saphyr-parser が外れた
  - テスト: yaml.rs のテストを移し、木の型・タグ付きの集合の位置・文字の途中を指す位置・feature `json` の写しを足した
    （feature 無しで 11 本・`json` 付きで 15 本・doc テスト 4 本）
  - fuzz: `crates/shikuwasa/fuzz`（`parse`。読み込み・位置が入力の中の文字の境界を指すこと・`to_json`）と種 3 つ
    （frontmatter・OpenAPI・別名とタグ）。fuzz.yml の対象に足した
  - ci.yml の package の検査（LICENSE の同梱を含む）に shikuwasa を足し、既定の feature（json 無し）でのテストを 1 行足した（ワークスペースのテストでは json 付きになる）。publish-crate・verify・release スキル、
    CLAUDE.md（依存の向きの図・凍結した設計判断・「1 実装で共有する箇所」の YAML の節・汎用ライブラリ）、docs の
    「開発者向け」（crate の一覧・依存の図・凍結した設計判断の表）を直した
  - crates.io の名前は 5 つ（shikuwasa・amanatsu・hebesu・jabara・kunenbo）とも空いている（11-22 に確かめた）
- 確かめたこと: `cargo test --workspace`（スナップショットとキャッシュの指紋を含めて通った = `CACHE_FORMAT_VERSION` は
  据え置き）・main と切り出し後の setoka で docs の dist（312 ファイル）がバイト単位で同じ・fuzz の対象の本体を
  スクラッチの crate で型検査して動かした（開発コンテナに C++ コンパイラが無く libfuzzer-sys をビルドできない）
- fuzz（2 回目）: レビュー指摘を直した後（5198ec6）にも fuzz.yml を手動実行し、6 対象とも成功（shikuwasa の `parse` は
  600 秒で 308 万回・panic、ハング、メモリ超過なし）。shikuwasa 0.1.0 の publish の前の fuzz を兼ねる
- レビュー指摘 2 件（PR #108）
  - [P2] saphyr が値を作れない循環した別名（`&a [*a]` の `*a`。BadValue）を値なしにしていた。frontmatter の
    `aliases: &a [*a]` が「実際: 値なし」になり、値なしは未指定として素通りする書き方もあった。`Kind::Unresolved` を
    足して区別し、切り出し前と同じ「実際: 値」の型の違い（終了コード 2）に戻した。`to_json` は従来どおり null
  - [P3] `line_col` が LF だけを数えていた（yaml.rs のときから）。YAML 1.2 と saphyr は CR だけの改行も認めるので、
    CR 区切りの文書のエラーが 1 行目を指していた。LF・CR・CRLF を数える（CRLF は 1 つ）
- fuzz: ブランチ（3e93073。上の 2 件を直す前）で fuzz.yml を手動実行し、6 対象とも成功（shikuwasa の `parse` は
  600 秒で 397 万回・panic、ハング、メモリ超過なし。ハーネスもここで初めてビルドした）
- 103 への注意（まだ確かめていない）: amanatsu は shikuwasa（json）に依存する。path の依存は crates.io に公開するときに
  版が要り、`cargo package -p amanatsu` は依存を crates.io から取ろうとする。103 の始めに、path の依存に `version` を
  付けて shikuwasa と amanatsu を 1 回の `cargo package` にまとめれば CI の toolchain で通るかを確かめる。通らなければ
  103 の package の検査を shikuwasa の公開まで外す（公開は取り消せないので、確かめる前に急いで publish しない）
  → 103 に着手する前（11-23）にユーザが shikuwasa 0.1.0 を publish したので、確かめるまでもなく
  `cargo package -p amanatsu` は crates.io の shikuwasa で通った
- 工数: 小〜中

### 103 amanatsu（API 仕様の HTML 化） ✅

**概要**: setoka-render の `apispec` を crate amanatsu に切り出す。OpenAPI 3.x / Swagger 2.0 / JSON Schema を、
JS なしの静的 HTML にする。

- 現状: 上の「現状の確認」の「切り出す機能」
- やること: crate を作り（shikuwasa に依存）、setoka-render から使う。`escape_html` は amanatsu が持つ。
  setoka 側の検査（`speccheck.rs`。setoka の診断に変える部分）は setoka-render に残す。HTML が切り出しの前と
  変わらないことをスナップショットで確かめる
- 判断点: 出力の文言（日本語のままにするか、文言を差し替えられるようにするか）/ 見た目の CSS を crate に
  同梱するか、クラス名を README に書くだけにするか / 公開 API（`SpecFiles` の trait・エラーの型）
- 非互換と注意: なし（HTML を変えない）。ログ（stderr）だけ変わる: build の API 仕様の警告に `page=` が付き、
  パースの失敗の理由が文の中に入る（以前は `error=` の欄）。check では `$ref` 先を読めないときの WARN の行が
  出なくなる（同じ内容を `spec-error` の診断で出している）
- 決定（11-23 に判断点への応答が無かったので推奨案で仮決めし、同じ日にユーザがそのまま確定した）
  - 出力の文言は日本語のまま（tankan・shikuwasa と同じ。README に書いた）
  - CSS は setoka のテーマに残し、出力のクラスの一覧と構造を amanatsu の README に書く（CSS を 2 か所に持たない）
  - 公開 API は今の形: `render`（`Rendered` = HTML と警告）・`check`（`Issue` の一覧）・`SpecKind`・`SpecFiles`
    （読み込みのエラーは利用者に見せる文字列）・`NoFiles`・`error_box`・`escape_html`。フェンスの言語名
    （openapi / jsonschema）との対応は setoka に残す
  - 警告はログに出さず `Rendered::warnings` で返す（amanatsu は tracing に依存しない）。setoka がページ名を付けて
    ログに出す
- やったこと
  - `crates/amanatsu/`（0.1.0。`lib.rs`・`render.rs`・README・LICENSE 2 つ）。`render.rs` は setoka-render の
    `apispec/render.rs` を `git mv` で移し、`tracing::warn!` の 4 か所を警告の返り値にした。テスト 29 本も移した
  - setoka-render: `apispec.rs` は言語名と `SpecKind` の対応・警告をページ名付きでログに出す包みだけにし、
    `speccheck.rs` は `amanatsu::check` を使う。`highlight.rs` の `escape_html` は amanatsu の 1 実装を使う
    （setoka-render の写しを消した）。setoka-render の依存から serde_json と shikuwasa が外れた
  - ワークスペースの `shikuwasa` の依存に `version = "0.1.0"` を書いた（公開する amanatsu が crates.io の shikuwasa を
    指すため）
  - ci.yml の package の検査・publish-crate・verify・release スキル・CLAUDE.md（依存の向きの図・特別レンダリング
    言語・外部ファイル参照の節・汎用ライブラリ）・docs の「開発者向け」（crate の一覧・依存の図）を直した。shikuwasa を
    「公開済み 0.1.0」にした
- 確かめたこと: `cargo test --workspace`（1177 本。スナップショットとキャッシュの指紋を含む = `CACHE_FORMAT_VERSION` は
  据え置き）・clippy・main と切り出し後の setoka で docs の dist（312 ファイル。API 仕様のページを含む）がバイト単位で
  同じ（docs の「開発者向け」を直す前に比べた）・壊れた仕様と読めない `$ref` の check の診断と終了コードが main と同じ・
  `cargo package -p amanatsu`（shikuwasa 0.1.0 が公開済みなので通る。9 ファイル）・`cargo doc -p amanatsu` に警告なし
- 未確認: fuzz の対象は足していない（判断点に無かった。必要なら候補にする）
- レビュー指摘 4 件（PR #109。公開の前に文書を動きに合わせた。setoka の出力は変えない）
  - [P2] README の `SpecFiles` の例が、`$ref` から渡されたパスをそのまま読んでいた（パスの正規化は字句の上だけで、
    シンボリックリンクで外へ出るものを止めない）。最初の例を `NoFiles` にし、ファイルを読む例は `canonicalize` した
    結果が基準の下にあるかを確かめる実装にした（スクラッチの crate でビルドし、外を指すリンクを断ることを確かめた）。
    `SpecFiles` の rustdoc にも書いた
  - [P2] `escape_html` の説明が属性値全般に使えるように読めた（`'` は変換しない）。HTML のテキストと二重引用符で
    囲んだ属性値に限ると書いた（変換を足すと setoka の出力が変わるので、動きはそのまま）
  - [P3] `check` の `fatal` を「描画で文書全体がエラーボックスになる」と書いていたが、参照先のファイルを読めないときは
    `fatal` でも描画は注記になる。`fatal` は検査の上での重大度と書き直し、`check` が見る範囲（文書の中の参照の指す先・
    循環は見ない）を rustdoc と README に書いた
  - [P3] 参照ファイルの上限（16）が数えるのは読み込みとパースに成功したファイルだけ（読めない参照先が多いとその数だけ
    `SpecFiles::read` を呼ぶ）。動きはそのままにして、README・rustdoc・定数のコメントに書いた
  - 上の 3 つの動き（上限は読めたファイルだけ・check は文書の中の参照を見ない・参照先を読めないとき描画は注記）を
    テスト 3 本で固定した
  - 再レビュー [P3] `check` の文言を「描画と同じ」と書いていたが、同じなのはパースの失敗と対応していない版の
    エラーボックスだけ（参照先のファイルの問題は、描画では「User（読み込み失敗）」と短く、`check` はパスと理由を含む）。
    rustdoc・README・コメントを「検査用の文言で報告する」に直した
- 工数: 中

### 104 hebesu（日本語の表記ゆれの検査） ✅

**概要**: setoka-core の `lint.rs` から、日本語の表記ゆれの検査（全角英数・半角カナ・長音符のゆれ・用語辞書）と
自動修正を crate hebesu に切り出す。文字列を受ける関数として作り直し、setoka-core は Markdown から取り出した
文字列を渡す側になる。

- 現状: 上の「現状の確認」の「切り出す機能」。抑制（`lintDisable`・行コメント）と診断の形は setoka-core の
  `suppress.rs`・`diagnostics.rs` にある
- やること: 文字列と位置を受けて、見つかったゆれ（位置・提案）を返す API を作る。長音符のゆれは複数の文書に
  またがる（多数派へそろえる）ので、その集計の形も決める。setoka-core の lint はそれを使い、診断・抑制・
  自動修正の結果が切り出しの前と同じであることを確かめる。単独のコマンド（Markdown を読んで検査する CLI）を
  出すか決める（延期可）
- 判断点: API の形（1 つの文字列ごとか、文書の集まりか）/ 単独の CLI を出すか（出すなら Markdown を読むために
  comrak に依存する）/ ルールの名前（setoka の `fullwidth-alphanumeric` などとそろえるか）
- 非互換と注意: なし（診断と自動修正の結果を変えない）
- 決定（11-23。ユーザが推奨案で決めた）
  - API はテキストごとの関数と集計器: 全角英数（`fullwidth_alphanumeric`）・半角カナ（`halfwidth_kana`）・用語辞書
    （`term_variants`）は文字列を受けて `Finding`（バイトの範囲・見つけた表記・候補・日本語の説明）を返す。長音符のゆれは
    `ChoonTally` にテキストを位置の印（使う側が決める型）と一緒に足していき、`finish` で少数派の出現を受け取る。
    setoka は hebesu の文言を使い、`term-variant` だけ「（lint.terms）」を足す
  - 単独の CLI は v0.23 へ延期（Markdown を読むために comrak に依存し、コードブロックを除く等の決めごとも要る）
  - ルールの名前は setoka の診断の名前とそろえる（`Rule::name` = `fullwidth-alphanumeric` など）
- やったこと
  - `crates/hebesu/`（0.1.0。依存ゼロ。`lib.rs`・`tests.rs`・README・LICENSE 2 つ）。中身は setoka-core の `lint.rs` の
    `check_char_classes`・`check_katakana_choon`・`check_terms`・`char_class_runs`・`to_fullwidth_kana` を、Markdown と
    診断から切り離して移したもの（判定と並び順は変えない）
  - setoka-core の `lint.rs` は Markdown からテキストを取り出して hebesu に渡し、`wording_diagnostic` で診断に変える
    だけにした。ルールの名前が hebesu と同じことのテストを足した
  - ci.yml: package の検査に hebesu を足し、kabosu の依存ゼロの検査を hebesu にも掛けた
  - publish-crate・verify・release スキル・CLAUDE.md（依存の向きの図・汎用ライブラリ・「fmt と診断」の節）・docs の
    「開発者向け」（crate の一覧・依存の図）を直した。amanatsu を「公開済み 0.1.0」にした
- 確かめたこと: `cargo test --workspace`（1192 本。setoka-core の lint のテスト = Markdown から診断と `fix` までを
  書き換えずに通した）・clippy・main の setoka と比べて、4 つのルールを含む原稿の `lint --format json`・`lint --fix` で
  直した結果・docs の `check --format json` が同じ・`cargo package -p hebesu`（9 ファイル。package 後の manifest に依存が
  無い）・README の例をスクラッチの crate で動かした
- レビュー指摘 2 件（PR #110）
  - [P2] ci.yml の依存ゼロの検査が `[dependencies]` の見出しの完全一致だけを見ていた。package 後の正規化された
    manifest では依存が `[dependencies.serde]` の個別のテーブルになるので、依存を足しても通っていた（kabosu で v0.14 から
    使ってきた検査の穴）。`[dependencies.` で始まる見出しも見るようにし、依存のある shikuwasa の manifest で見つかる
    ことも確かめる行を足した（正規表現が manifest の形と合わなくなったら気付く）。手元で偽の依存を足して止まることを
    確かめた
  - [P3] hebesu の結果の範囲は重なることがある（複数の辞書の項目など）ので、自動修正では重なる候補を選別してから後ろから
    置き換える必要がある、と `Finding::range` と README に書いた（setoka の `apply_fixes` はこの選別をしている）
- 工数: 中〜大（CLI は延期可）

### 105 jabara（開発サーバ） ✅

**概要**: setoka-server を crate jabara に置き換える。静的ファイルの配信・ライブリロード・ファイルの監視・
Host / Origin の検査・シンボリックリンクの遮断を、ほかの静的サイトの道具からも使えるようにする。

- 現状: 上の「現状の確認」の「切り出す機能」。CLAUDE.md の「watch と dev サーバ」の注意（出力ディレクトリの
  除外・イベントの種類で絞る・隠しディレクトリの判定は相対パス・Host / Origin の検査は IP を通す）は、この
  実装が受け持っている
- やること: setoka-server を jabara に改名し、setoka の都合で決めた部分（ライブリロードの経路 `/__livereload`・
  `base_path` の扱いなど）を設定で渡せるようにする。setoka-cli から使う。serve のテストは TCP をバインドするので、CI での
  動かし方は今のまま
- 判断点: 公開 API の形（`ServeOptions`・`watch` の引数）/ setoka の都合で決めた名前（`/__livereload` など）を
  どこまで設定にするか
- 非互換と注意: なし（dev / preview の動きを変えない。403 の応答の本文とポートが使用中のときの文言も前と同じ）。
  ただし `RUST_LOG` で crate 単位にログを絞るとき、配信と監視のログの名前が `setoka_server` から `jabara` に変わる
  （`RUST_LOG=setoka_server=info` は `RUST_LOG=jabara=info` にする。`-q` / `-v` はレベルだけで絞るので変わらない。
  PR #111 のレビュー指摘）
- 決定（11-23。ユーザが推奨案で決めた）
  - 公開 API は今の形（`serve`・`ServeOptions`・`watch`・`WatchIgnore`・`WatchHandle`・`WatchFailure`・`ReloadNotifier`・
    `base_path`・`PathGuard`・`ServerError`）に、`ServeOptions::new(dir, host, port)` を足す（`#[non_exhaustive]` にして、
    後で項目を足しても使う側が壊れないようにした）
  - setoka の都合の名前で設定にするのはライブリロードの経路だけ（`ServeOptions::live_reload_path`。既定は `/__livereload` で、
    setoka は既定のまま）。404.html を返すことと base の扱いは今のまま README に書いた
  - 文言は日本語のまま。setoka のコマンドや設定への案内は setoka-cli が足す（下）
- やったこと
  - `crates/setoka-server` を `git mv` で `crates/jabara`（0.1.0。公開する）にし、README・LICENSE 2 つを足した
  - `ServeOptions` に `new` と `live_reload_path` と `forbidden_hint`（Host / Origin で断ったときの 403 の応答に添える案内）を
    足した。403 の本文と `ServerError::PortInUse` の文言から setoka の案内（`setoka.toml` の `[dev] allowed_hosts`・`--port`）を
    外し、setoka-cli の `serve_dist`（`commands/preview.rs`）が同じ文言を渡す・足すようにした
  - テスト: ライブリロードの経路を変えられる・`ServeOptions::new` の既定値の 2 本を足した（jabara は 36 本）
  - 依存の向き（`setoka-cli → jabara`）と、CLAUDE.md・verify・release・publish-crate スキル・`.devcontainer/README.md`・
    docs の「開発者向け」（crate の一覧・依存の図・監視の説明）・ci.yml の package の検査を直した。hebesu を「公開済み 0.1.0」にした
- 確かめたこと: `cargo test --workspace`（1194 本。setoka-cli の `build --watch`・`dev`・`preview` の結合テストを含む）・clippy・
  ポートが使用中のときの `setoka preview` の文言と終了コード 2・Host を偽った要求への 403 の本文が main のバイナリとバイト単位で
  同じ・`cargo package -p jabara`（13 ファイル）・`cargo doc -p jabara` に警告なし・README の例をスクラッチの crate でビルドした
- レビュー指摘 3 件（PR #111）
  - [P2] `live_reload_path` が `/` で始まらない（`_reload`）・base が `/` で `:` や `*` で始まる・base と同じ経路
    （`/docs/` に `/docs`）だと、`serve` が `ServerError` を返す前に router の組み立てが panic した。router に渡す前に
    検査して `ServerError::InvalidLiveReloadPath` で返すようにし（`/` で始める・`/` だけ・`?` `#`・base と同じを断る）、
    `{` `}` `:` `*` は base と同じく文字どおりに扱うようにした（`{b}` は変数として扱われていた）。base 3 通り
    （`/a{b}/` を含む）× 経路 9 通りで panic しないことと、不正な経路の起動エラーをテストした。`ServerError` も
    `#[non_exhaustive]` にした。再レビューの指摘で、base と同じかは router に登録する形（`{` `}` を `%7B` `%7D` に
    したもの）で比べるようにした（`/a{b}/` と `/a%7Bb%7D` が検査を通り、同じ経路として登録されて panic していた）
  - [P3] `PathGuard` に渡るパスを「絶対パス」と書いていたが、`dir` に相対パスを渡すと相対のパスが渡っていた。
    `serve` の初めに `std::path::absolute` で絶対パスにするようにした（setoka は絶対パスを渡しているので変わらない）
  - [P3] `RUST_LOG` で crate 単位に絞るときの名前が `setoka_server` から `jabara` に変わることを、上の「非互換と注意」と
    jabara の README に書いた（リリースノートに載せる）
- 工数: 小〜中

### 106 kunenbo（出力先への安全な書き込み） ✅

**概要**: setoka-core の `output.rs` から、出力先への安全な書き込み（相対パスの検証・シンボリックリンクの
検査・変わったときだけ書く・一時ファイルからの置き換え・残ったファイルの掃除）を crate kunenbo に切り出す。
あわせて、書き込みの口を clippy で縛る（10-12 レビューの R8）。

- 現状: 上の「現状の確認」の「切り出す機能」
- やること: 汎用の部分を crate にし、setoka の生成物の種類を持つ出力の記録（`OutputTracker` と `OutputKind`）は
  setoka-core に残すか、種類を型の引数にして kunenbo に入れるかを決める。clippy の `disallowed-methods`
  （`clippy.toml`）で `fs::write` などを禁じ、kunenbo と `rewrite_source` の実装だけ許す
- 判断点: 出力の記録を kunenbo に入れるか / `rewrite_source`（原稿への書き込み）も kunenbo に入れるか
- 非互換と注意: なし（出力・キャッシュ・ログの文言を変えない）。ただし `dist/_search/index` がシンボリックリンクのときの
  エラーの先頭のパスが `…/_search/index/0000.bin` から `…/_search` に変わる（前はリンクを辿ってディレクトリを作った後の
  書き込みで断り、今は作る前に断る。どちらも書かずに終了コード 2）。また、`public/` に `.kunenbo-tmp-` に数字が続く名前
  （大文字小文字は区別しない）のファイルやディレクトリがあると、build が「出力先として使えない相対パスです」で終了コード 2 に
  なる（kunenbo が一時ディレクトリに使う名前。PR #112 の 5 回目のレビュー。`.nojekyll` などほかの隠しファイルは今までどおり
  配る。content の同伴アセットは元から隠しファイルを配らない）
- 決定（11-23。ユーザが推奨案で決めた）
  - 出力の記録（`OutputTracker`・`OutputKind`）とマニフェストは setoka-core に残す。kunenbo は生成物の種類を持たない
  - `rewrite_source`（原稿への書き込み）は setoka-cli に残す
  - R8 の範囲は書き込み・削除・作成: std::fs の `write`・`remove_file`・`remove_dir`・`remove_dir_all`・`rename`・`copy`・
    `create_dir`・`create_dir_all`・`File::create`・`File::create_new`・`OpenOptions::open` を禁じる。許すのは kunenbo・
    `rewrite_source`・`setoka new` の雛形の書き出し・テストのコードだけ。キャッシュ（`cache.rs`）・setoka-index・setoka-render の
    ディレクトリの作成と削除は、経路のリンクを検査する kunenbo の口に替える（一覧は PR #112 のレビューでリンクの作成・
    `set_permissions`・`tokio::fs` などを足した。下の「別のエージェントによるレビュー」）
- 実装で決めたこと（判断点ではない。変えるならレビューで）
  - kunenbo はログを出さない（tracing に依存しない）。掃除の警告は `remove_orphans` のコールバック（`OrphanWarning`）で渡し、
    setoka-core の `output::remove_orphans` が切り出しの前と同じ文言・target（`setoka_core::output`）でログに出す。戻り値の
    構造体にしなかったのは、途中の削除の失敗で `Err` を返すときに、それまでの警告が消えるため
  - setoka の crate は kunenbo に直に依存せず、`setoka_core::output` の再エクスポートを通す（依存の向きは setoka-core →
    kunenbo だけ。呼び出し側は変えていない）
  - 大文字小文字の付け直しの一時名を `.{name}.setoka-case-{n}` から `.kunenbo-case-{n}` にした（2 回の rename の間だけ
    ある名前で、出力は変わらない。元の名前を含めないので、上限に近い長さの名前でも付け直せる。PR #112 の再レビューで短くした）
  - mikan は当面 crate の `clippy.toml` で縛りを外す（11-23。ユーザが 3 案から選んだ）。mikan のテスト（fuzz の種の書き直し）が
    `fs::write` を使うが、mikan の src と Cargo.toml は検索 wasm の入力のハッシュに入っていて、テストのための属性 1 つでも wasm の
    作り直しが要るため。いま作り直すと wasm のバイトが変わり（rustc・wasm-opt の版で変わる）、「出力が切り出しの前と変わらない」を
    wasm 以外でしか言えなくなる。mikan はファイルへ書かないので、縛りを外しても失うものは小さい。**次に検索 wasm を作り直すとき**
    （v0.23 の vaporetto 0.7 か mikan の版上げ）に、テストに `cfg_attr(test, allow(…))` を足して `clippy.toml` を消す（下の
    「その他の候補」）。今は `cargo package --list -p mikan` に `clippy.toml` が入るが、mikan の publish には版上げ＝wasm の
    作り直しが要るので、その前に消す（publish-crate スキルの手順で一覧に無いことを確かめる）
- やったこと
  - `crates/kunenbo/`（0.1.0。依存は same-file・walkdir。`lib.rs`・`guard.rs`・`write.rs`・`orphans.rs`・README・LICENSE 2 つ）。
    setoka-core の `output.rs` の `resolve_output_rel`・`ensure_no_symlink_under`・`ensure_symlink_free`・`write_if_changed`・
    `write_under`・`write_atomic_under`・`remove_dir_all_under`・`list_files_under`・`remove_orphans` を名前とエラーの文言を変えずに
    移し、`create_dir_all_under`・`remove_file_under` を足した。テストも移した（kunenbo は 30 本と doc テスト 1 本）
  - setoka-core の `output.rs`（1184 行 → 518 行）は kunenbo の再エクスポートと、出力の記録・マニフェスト・掃除のログだけにした。
    `save_manifest` の重複したディレクトリの作成を消した（`write_under` が作る）。setoka-core の依存から same-file を外した
  - キャッシュの `pages/` の作成と掃除・setoka-index の `_search/index` の作成・setoka-render の出力先の作成を kunenbo の口に替えた
  - ルートの `clippy.toml`（`disallowed-methods` 11 個。理由の文言に通すべき口を書いた）。kunenbo は crate のルートで許し、
    `rewrite_source`・一時ファイルの作成（`create_temp_beside`）・`setoka new` の `run` は関数に `#[expect(…, reason)]` を付けた。
    テストは setoka-core・setoka-render・setoka-cli・jabara のルートの `cfg_attr(test, …)` と、結合テスト 11 ファイルの先頭で許した
  - ci.yml（package の検査に kunenbo を足した・clippy の注記）・CLAUDE.md（依存の向きの図・汎用ライブラリ・「出力先への書き込み」の
    節）・verify・release・publish-crate スキル・docs の「開発者向け」（crate の一覧・依存の図）を直した。jabara を「公開済み 0.1.0」にした
- 確かめたこと: `cargo test --workspace`（1207 本）・clippy・fmt・非テストのコード（setoka-render）に `fs::write` と
  `fs::remove_dir_all` を足すと clippy が理由の文言付きで落ちること（確かめて戻した）・main（b24a235）の setoka と比べて、docs の
  dist と `.setoka`（キャッシュ・マニフェスト）が `--force` の build・続けての増分の build・ページを 1 つ消したときの掃除のどれでも
  バイト単位で同じ・マニフェストに不正なパスを入れたときの警告の文言が同じ・`cargo package -p kunenbo`（11 ファイル）・
  `cargo doc -p kunenbo` に警告なし・README の例をスクラッチの crate で動かした・`build-search-wasm.sh --check`（mikan の src は
  変えていない）
- レビュー指摘 3 件（PR #112）
  - [P2] 経路の検査（`ensure_no_symlink_under`・`ensure_symlink_free`）は `strip_prefix` の字句の前方一致だけを見ていて、残りの
    `..` を畳まないので、`root/a/../../outside` が検査を通って root の外を指した（新しく足した `create_dir_all_under`・
    `remove_file_under` は `&Path` を受けるので、外に作る・外を消すことができた）。root より後ろに通常の名前以外の要素
    （`..`）があれば、ファイルシステムに触る前に断るようにした。setoka が渡すパスには `..` が無い（設定と出力の相対パスの検証・
    配信は `ServeDir` が `..` を断る）ので、setoka の動きは変わらない
  - [P2] `write_atomic_under` は固定名の `{rel}.tmp` に `fs::write` してから rename していたので、`report.json.tmp` という別の
    ファイルがあると、`report.json` を書いたときに消えた（main から引き継いだ動き）。同じディレクトリに、まだ何も無い名前
    （`.kunenbo-tmp-{n}`。再レビューで出力のファイル名を含めない形にした）で `create_new` で排他的に作り、失敗したら作った一時ファイルを消すようにした（置かれた
    リンクも辿らない）。setoka の `.setoka/cache/global.json` の一時ファイルの名前が変わるが、書き終えたら残らない
  - [P3] キャッシュの `pages/` の掃除が `remove_file_under`（末端のリンクも断る）を通るようにしたことで、要らないリンクが消えずに
    残り、同じパスの原稿を戻すとそのリンクでキャッシュの保存が断られて build がエラーになった（この PR で入った後退）。
    `remove_file_under` は親までの経路を検査し、末端のリンクはリンク自体を消す（リンク先は辿らない）ようにした（main と同じ
    動き）。`remove_orphans` は今までどおり末端のリンクも消さずに飛ばす（前回の一覧は書き換えられうる記録なので）
  - 確かめたこと: 3 件それぞれのテストを足した（kunenbo 36 本・setoka-core の cache に 1 本）。修正の後も main の setoka と
    docs の dist と `.setoka` がバイト単位で同じ
- 別のエージェントによるレビュー（PR #112。上の 2 件と同じ指摘を除く）
  - [P2] `clippy.toml` の一覧に、書き込み・作成にあたる経路が漏れていた（今の非テストのコードには無い）。`DirBuilder::create`・
    `hard_link`・`soft_link`・`set_permissions`（リンクを辿って権限を変える）・`std::os::unix::fs::symlink`・Windows の
    `symlink_file` / `symlink_dir`・jabara が使える `tokio::fs` の同じ種類の関数と、経路を検査しない `kunenbo::write_if_changed` を
    足し、`setoka_core::output` からの `write_if_changed` の再エクスポートをやめた（setoka に呼び出し元は無い）。OS や依存によって
    パスが無い項目には `allow-invalid = true` を付けた。非テストのコードに書くと落ちることを確かめた（R8 の範囲「書き込み・削除・
    作成」の中で、一覧を足しただけ）
  - [P3] 上の「非互換と注意」の `_search/index` のエラーの文言の違い。main と同じにするにはリンクを辿って作る必要があるので、
    文言は変えずに記録した
  - [P3] mikan の `clippy.toml` は今の `cargo package --list -p mikan` に入る（「配布物に入らない」は publish の前に消すことに頼る）。
    コメントと上の記録を直し、publish-crate スキルの手順に一覧に無いことを確かめる 1 行を足した
  - [P3] ルートの `clippy.toml` のコメントに mikan の例外を足した・CLAUDE.md の依存の図の 2 列が続いて読める行を分けた・verify
    スキルの `touch` の理由を「新しく clippy.toml を置いたときは clippy が気付かない」に直した
  - 直さなかったもの: キャッシュの `load` は `pages/` のリンクも辿って読む（main と同じ。`pages/` にリンクを置ける人は同じ中身の
    通常のファイルも置けるので、リンクだけ読まないようにしても守れるものが無い）。大文字小文字の付け直しの一時名が 1 バイト
    長くなった件は、下の再レビューで一時名を元の名前に依らない形にして解消した
- 再レビューの指摘 3 件（PR #112）
  - [P2] 基点の末尾に区切りがある（`dist/`）と、`symlink_metadata` はリンクを辿ってリンク先のディレクトリを返すので（POSIX の
    パスの解決）、基点自身のリンクの検査を通り、配下の書き込みがリンク先へ届いた（切り出しの前からの動き）。経路の検査は
    基点を構成要素から組み直して末尾の区切りを落としてから見るようにし、`remove_file_under` の削除と setoka-core の
    `OutputTracker::new` も同じようにした。setoka-config は出力先を構成要素から組み直すので、setoka の動きは変わらない
  - [P3] `write_atomic_under` の一時ファイルの名前に出力のファイル名を含めていたので、上限（多くの FS で 255 バイト）に近い
    名前では一時ファイルだけが作れなかった（前の `{rel}.tmp` なら書けた長さでも）。名前を `.kunenbo-tmp-{n}` にした（同じ
    ディレクトリのほかの書き込みとは `create_new` で分かれる）。大文字小文字の付け直しの一時名も `.kunenbo-case-{n}` にした
  - [P3] 開いたファイルの権限の変更（`std::fs::File::set_permissions`・`tokio::fs::File::set_permissions`）と、tokio の Windows の
    リンクの作成（`tokio::fs::symlink_file`・`symlink_dir`）が一覧に無かった。足して、原稿の一時ファイルに権限を引き継ぐ
    `rewrite_source` は関数の `#[expect]` の理由に書き足した。足した項目が非テストのコードで落ちることを確かめた
  - 確かめたこと: 3 件それぞれのテストを足した（kunenbo 39 本・setoka-core の `OutputTracker` のテストに 1 つ）
- 3 回目のレビューの指摘 2 件（PR #112）
  - [P2] 上で足した「長い名前でも大文字小文字を付け直せる」のテストが、旧表記のパスの `exists()` で改名を確かめていたので、
    大文字小文字を区別しない FS（macOS・Windows の test-cross）では改名に成功しても true になって落ちた。ディレクトリの
    列挙で実際の名前を見るようにした
  - [P2] 一時名を `.kunenbo-tmp-{n}` にしたことで、出力先がまだ無い `.kunenbo-tmp-0` を `write_atomic_under` で書くと、最初の
    一時名が出力先そのものになり、書き終わる前の中身が見えた。出力先と同じ名前（大文字小文字を畳んで比べる）の候補を飛ばす
    ようにし、テストを足した（kunenbo 40 本）
- 4 回目のレビューの指摘 1 件（PR #112）
  - [P2] 一時ファイルを出力先と同じディレクトリに直に置いていたので、`report.json` の書き込みが `.kunenbo-tmp-0` を一時ファイルに
    使っている間に、別の書き込みが `.kunenbo-tmp-0` を出力先にすると、後者の rename が前者の一時ファイルを置き換え、どちらも
    成功したまま `report.json` に後者の中身が入り、後者の出力は消えた。同じディレクトリに一時ディレクトリ（`.kunenbo-tmp-{n}`）を
    `create_dir` で排他的に作り、その中に書いてから rename し、一時ディレクトリを消すようにした。中身の入ったディレクトリは
    ファイルの rename では置き換えられないので、衝突したら後の書き込みがエラーになる
  - 確かめたこと: 書き込みの途中を再現したテストを足した（kunenbo 41 本）。2 つのスレッドで同時に書く試験を 300 回ずつ
    行い、修正前（33da1bc）は 180 回、両方が成功したまま中身が失われ、修正後は 0 回（92 回は後の書き込みがエラー）だった
- 5 回目のレビューの指摘 1 件（PR #112）
  - [P2] `report.json` の書き込み中に、別の書き込みが一時ディレクトリの下（`.kunenbo-tmp-0/data`）を出力先にすると、後者の
    rename が前者の一時ファイルを置き換え、どちらも成功したまま中身が入れ替わった。すき間を 1 つずつふさぐのをやめ、
    `.kunenbo-tmp-` に数字が続く名前（大文字小文字は区別しない）を一時ディレクトリ専用にして、それを含む相対パスへは
    `write_under` も `write_atomic_under` も書かないようにした（出力先と同じ名前の一時名を飛ばす処理は要らなくなったので消した）。
    setoka への影響は上の「非互換と注意」
  - 確かめたこと: 一時ディレクトリの名前とその下を断るテスト・書き込みの途中を再現したテスト・2 つのスレッドで同時に書く
    回帰テスト（B は必ず断られ、`report.json` は A の中身）を足した（kunenbo 42 本）。setoka の雛形の `public/` に
    `.kunenbo-tmp-0` を置くと build が終了コード 2、消すと通ることを確かめた
- 6 回目のレビューの指摘 2 件（PR #112）
  - [P2] 一時ディレクトリの名前の判定は大文字小文字だけを畳んでいたが、Windows の通常のパスの解決（Win32）は名前の末尾の
    ピリオドと空白も落とすので、`.kunenbo-tmp-0./data` は判定を通ったうえで `.kunenbo-tmp-0/data` と同じ一時ファイルを指した
    （レビューは標準ライブラリと Win32 の仕様から。実機では未確認）。末尾のピリオドと空白を落としてから比べるようにした
    （ほかの OS では別の名前だが、規則を 1 つにするため同じく断る）。Windows の 8.3 形式の短い名前（`KUNENB~1`）や代替データ
    ストリームで同じディレクトリを指す書き方は、名前の文字列では見分けられないので対象外とし、関数の説明と README に書いた
  - [P3] `list_files_under` が一時ディレクトリの中も挙げるので、結果を `remove_orphans` に渡すと、同時に動く書き込みの
    一時ファイルが消え、その書き込みが NotFound で失敗した。`list_files_under` は一時ディレクトリの中を挙げず（`rel_dir` に
    含めても断る）、`remove_orphans` は一時ディレクトリの下のパスを消さずに `Skipped` で知らせるようにした
  - 確かめたこと: 末尾のピリオドと空白の表記を断るテストと、一時ディレクトリの中を列挙せず掃除でも消さないテストを
    足した（kunenbo 43 本）
- 工数: 中

### 107 docs ゲートの一本化と dogfooding ✅

**概要**: ci.yml と verify スキルに二重に書いている docs ゲートを、1 つのスクリプトにまとめて両方から呼ぶ
（10-07 見直しの F6）。v0.22 の切り出しを、文書（CLAUDE.md の依存の図・`publish-crate` スキル・docs の
開発者向けページ）に反映して通して確かめる。

- 現状: 上の「現状の確認」の「検証」。行番号や件数を文書に直書きしている箇所もある（F6）
- やること: `scripts/docs-gates.sh`（仮の名前）に docs ゲートをまとめ、ci.yml と verify スキルから呼ぶ。
  Bash 3.2 で動くように書く。CLAUDE.md の依存の向きの図・`publish-crate` スキルの表・docs の
  `development/index.md` の crate の図を 5 つの crate を含めて直す
- 判断点: スクリプトの名前と、e2e の確認も同じスクリプトにまとめるか
- 非互換と注意: なし（setoka の動きは変えない。検証の手順だけ）
- 決定（11-23。ユーザが推奨案で決めた）
  - スクリプトの名前は `scripts/docs-gates.sh`
  - まとめるのは docs ゲートだけ。e2e（ci.yml の約 550 行）は ci.yml に残し、v0.23 で Windows の e2e とあわせて扱う
    （GNU の `sed -i` や inotify を前提にした確認が多く、macOS 標準の Bash 3.2 で動かすには書き直しが要る）
  - `docs/setoka.toml` の引用の行番号（27-47）は直書きをやめ、スクリプトが原稿の `lines=` から読んで確かめる。
    CLAUDE.md とスキルからは行番号を消し、何を見ればよいかを書く（F6 の対処案）
  - 11-24 に変更（ユーザが決めた）: 範囲が `[markdown]` の表を漏れなく指しているかの検査は、スクリプトの awk ではなく、TOML を
    kabosu で読む setoka-config のテスト（`crates/setoka-config/tests/docs_excerpt_test.rs`）で行う。awk で TOML を読む検査に、
    有効な書き方での見逃しがレビューで 3 回続けて見つかったため（下の記録）。次のレビューで、原稿の引用も setoka の情報文字列の
    読み取りで読むために setoka-core のテストへ移し、さらに docs をビルドしたキャプションも同じ読み取りで照合するために、setoka-cli の
    結合テスト（`crates/setoka-cli/tests/docs_excerpt.rs`。kabosu は setoka-cli の開発用の依存）へ移した（7 回目のレビュー）。
    スクリプトは原稿も TOML も読まない
- 実装で決めたこと（判断点ではない。変えるならレビューで）
  - 公開する crate（`publish = false` の無いもの）が、docs の「開発者向け」・CLAUDE.md の汎用ライブラリの一覧・
    `publish-crate` スキルの表・ci.yml の package の検査にそろって載っているかをスクリプトで照合する（リリース判定の
    「5 つの crate を含む」を、手で見るのでなくゲートにした。名前は区切りまで照合する = mikan と mikan-wasm を取り違えない）
  - `setoka check` は GitHub Actions の中では `--format github`（注釈）、手元では人が読む形で出す
  - 止まった行と文言を出す（`grep -q` は何も言わずに止まるので、ERR の trap で行番号とコマンドを出す）
  - 最後の `--base-url /setoka/` のビルドの後に、既定の base で作り直す（verify の後に docs/dist を開けるように）
- やったこと
  - `scripts/docs-gates.sh`（Bash 3.2 で動く）に ci.yml の docs ステップの中身（check・build・配信ゲート・検索の照合・
    SSR フォールバックの検出・サブパスの favicon）を移した。ci.yml の docs ステップは、`&&` の混入の検査とスクリプトの
    呼び出しの 8 行になった（235 行 → 8 行）。verify スキルの 5 節は、手で写していたゲート（約 70 行）を消して
    スクリプトを呼ぶようにした
  - **見つけた既存の穴**: ci.yml の docs ステップの `grep -q A && grep -q B` の形の 10 行は、`bash -e` が && の左の失敗で
    止まらないので、A の側がゲートになっていなかった。1 行に 1 つへ分け、
    スクリプトへの `&&` の混入は検査で止める（今の形は下の 2 回目のレビュー）。分けた 10 個は今の原稿ですべて通った。CLAUDE.md の「`! cmd` を
    書かない」の節に、`&&` の注意を足した
  - `add-markdown-feature` スキルに `docs/setoka.toml` の 25-45 行目という古い行番号が残っていた（今は 27-47）。行番号を
    書かない形に直した。CLAUDE.md・verify・`add-markdown-feature`・`add-theme-asset` スキルの「ci.yml に grep を 1 行」は
    「`scripts/docs-gates.sh` に 1 行」に直した（例のパスも `docs/dist/…` に直した）
- 確かめたこと: スクリプトを今の原稿で実行してすべて通った・ci.yml から移した本体との差分が、`&&` の分割・`lines=` の
  検査・check の出力形式・crate の一覧の照合・最後の作り直しだけ・壊すと止まること（`&&` を分けた左のゲートの文字列・
  `lines=` を 1 行ずらす・範囲の終わりを途中にする・`publish-crate` スキルの表から kunenbo を外す。どれも止まった行か
  直す場所の文言が出た）・`bash -n` と ci.yml の「scripts の Bash 3.2 互換」と同じ grep。macOS のホスト（Bash 3.2）では
  実行していない（PR #114 のレビューで、macOS 標準の Bash 3.2 で全ゲートが通ることを確かめてもらった）
- PR #114 の CI の失敗 1 件: verify スキルに `docs/dist`（末尾の `/` 無し）と書いたので、`scripts/check-doc-refs.sh` が実在する
  パスとして照合し、`docs/dist` がまだ無い CI で落ちた（生成物を外すのは `docs/dist/` の形だけ）。`docs/dist/` に直した
- レビュー指摘 3 件（PR #114）
  - [P2] 引用の範囲の終わりの検査が直後の 1 行（空行か次の表）だけを見ていたので、用語集の途中に空行を入れて後ろの
    項目を引用から外しても通った。範囲の後ろから次の表（または終わり）までに、空行とコメント以外の行があれば止める
    ようにした
  - [P3] ci.yml の `&&` の混入の検査（`(grep|test) [^#]*&&`）は、引用符の中の `#`（`'<a href="#fig:deps">'`）で照合が
    止まり、その後ろの `&& test -f …` を見逃した。スクリプトのコメント以外の行には `&&` を書かない決まりにして、行の
    どこにあっても見つけるようにした（`ROOT` を求める行の `cd … && pwd` も `|| exit 1;` に書き換えた）
  - [P3] サブパス（`--base-url /setoka/`）の確認で止まると、docs/dist が /setoka/ 向けのまま残った。EXIT の trap で、
    止まったときも既定の base で作り直すようにした（終了コードは止まったときのまま）
  - 確かめたこと: 3 件それぞれ、指摘の手順で再現してから直し、直した後は止まる（または既定の base に戻る）ことを確かめた
    （用語集の途中に空行・`'<a href="#fig:missing">図 1</a>' … && test -f …` の行・存在しない favicon）
- 2 回目のレビューの指摘 2 件と、そこから広げて見直したこと（PR #114）
  - [P3] `&&` の検査が `&&` の前に空白以外の文字を要したので、前の行を `\` で継続して次の行を `&& test -f …` で始めると
    すり抜けた。[P3] 引用の範囲の検査が 1 列目の `[` だけを表の見出しとみたので、`[lint]` をインデントしただけで、`[lint]` と
    その設定を引用漏れと誤判定した
  - 2 件とも「書き方を 1 つずつ文字列で取り締まる」作りから来ていたので、作りを変えた
    - ゲートを素通りさせる書き方は `&&` だけでなく、`||`（`|| true` を含む）・`!` で始まる文・`set +e` もある。CI の別建ての
      正規表現をやめ、スクリプトが起動時に自分のソースを調べ、コメント以外の行にこれらがあればビルドの前に止まる
      （CI でも verify でも同じ検査が動く）。スクリプトの中の `||`（ルートへの `cd`・範囲の件数・漏れの取り出し・trap）は
      書き換えて無くした
    - 引用の範囲は、TOML の表の見出しを行頭の空白・末尾のコメント・括弧の中の空白・引用符付きのキー・`[[…]]` を許して
      見分け、「範囲の先頭が `[markdown]`・範囲の中に markdown の外の表が無い・範囲より後ろに `[markdown.…]` が無い・範囲の
      後ろから次の見出しまでが空行とコメントだけ」の 4 つで判定する（`[markdown.glossary.terms]` を最後の表と決め打ちしない。
      後ろへ足した表の漏れも見つける）。このときは「複数行の文字列・配列の中の `[` で始まる行は見分けないが、取り違えたときは
      止まる側に倒れる」と書いたが誤りだった（次のレビューで、黙って通る形が見つかった）
  - 同じ種類の書き方をほかでも探した: ci.yml（`bash -e` で、pipefail は無い）・ほかのワークフロー・CI が呼ぶ検査用の
    スクリプト（`set -euo pipefail`）。`|| true` は失敗する前提の出力を取ってから中身を照合する箇所、パイプは最後の
    `grep -q` が照合する箇所か SIGPIPE の確認、`&&` は制御の流れか終了コードの取得で、素通りになる所は無かった
  - 確かめたこと: 素通りの 6 通り（行頭の `&&`・引用符の中の `#` の後ろの `&&`・`|| true`・`||` で別のゲート・`!`・`set +e`）が
    起動時に止まる。引用の範囲は、止まってはいけない 4 通り（インデントした `[lint]`・`[lint] # コメント`・`[ lint ]`・インデント
    した `[markdown.glossary.terms]`）が通り、止まるべき 4 通り（用語集の途中の空行で漏れ・`[markdown.math]` をファイルの
    後ろへ移す・先頭がずれる・範囲が `[lint]` まで入る）が直す場所の文言付きで止まる
- 3 回目のレビューの指摘 2 件（PR #114）
  - [P3] 範囲より前を調べていなかったので、`[markdown.math]` を `[markdown]` の前へ移し、引用を `[markdown]` から始めると、
    数式の設定が引用から漏れても通った。範囲の外（前にも後ろにも）に `[markdown.…]` の見出しがあれば止め、表の見出しより前に
    `markdown.…` のキーがあっても止めるようにした
  - [P3] 用語集の複数行の文字列に `[lint]` だけの行があると、それを次の表の見出しと取り違え、その直前で範囲を切ると、文字列の
    残りと後ろの項目が引用から漏れても通った（上で「止まる側に倒れる」と書いたのは誤りだった）。TOML の文字列（`"…"`・`'…'`・
    `"""…"""`・`'''…'''`。エスケープを含む）と複数行の配列の中かどうかを追い、その外の行だけを見出しとみるようにした。範囲が
    値の途中で切れていれば止める
  - 確かめたこと: 判定の awk を取り出し、合成した TOML 9 通り（複数行の文字列・配列の中の `[..]` を含めて引用すると通る・
    その途中で切ると止まる・範囲より前の `[markdown.math]`・見出しより前の `markdown.gfm`・後ろの `[[markdown.items]]`・
    `[ "markdown" . math ] # c`・文字列の中の括弧とエスケープ）で確かめた。docs でも指摘の 2 つの手順で止まり、前の回の
    止まってはいけない 4 通りが通り、止まるべき 3 通りと素通りの 6 通りが止まることを確かめ直した
- 4 回目のレビューの指摘 2 件（PR #114）と、検査の場所の変更
  - [P3] `["mark\u0064own".math]` は TOML では `[markdown.math]` と同じ表だが、awk の見出しの判定はバックスラッシュを含む見出しを
    見分けず、この書き方で数式の設定を範囲の後ろへ移すと、引用から漏れても通った。[P3] 4・5 個の引用符で終わる複数行の文字列
    （内容の末尾に引用符を含める書き方）の後ろに同じ行で `]` が続くと、残った引用符を別の文字列の始まりと読んで閉じ括弧を
    見落とし、後ろの `[markdown.math]` の漏れを見逃した
  - awk で TOML を読む作りでは、有効な書き方のたびに直しが要る（3 回続いた）ので、ユーザが kabosu で読むテストへ移すと決めた。
    `docs_excerpt_test.rs` は、`[markdown]` に属するキーと値（その下の表・配列・インラインテーブルの中も）の位置から行の範囲を
    求め、原稿の `lines=` と一致するか、範囲の中に `[markdown]` の外のキー・値が無いかを見る。スクリプトから awk の TOML の
    読み取りを外した
  - 確かめたこと: テスト 2 本（docs の照合と、awk で見逃した書き方 = 複数行の文字列の中の `[lint]`・エスケープしたキー・
    4 個の引用符で終わる文字列と同じ行の `]`・`[markdown]` より前の表・インデントとコメント付きの見出しで、表の範囲を正しく
    求めること）。docs でも、エスケープしたキーで後ろへ移す・先頭がずれる・範囲が `[lint]` まで入る・用語集の途中の空行で漏れる
    の 4 通りで落ち、インデントとコメント付きの `[lint]` は通る
- 5 回目のレビューの指摘 2 件（PR #114）
  - [P3] 引用の範囲を `file="setoka.toml" lines=` の並びの文字列だけで拾っていたので、setoka が順不同で受け付ける属性を
    入れ替えた例（`lines=27-44 file="setoka.toml"`）を見逃し、実際の引用（27-47）と食い違っても通った（Rust のテストも docs ゲートも）。
    原稿の引用は setoka の読み取り（`collect_include_specs`）で読み、書き方の例（4 つのバッククォートの中のフェンスの行）も、その
    行を 1 つの Markdown として同じ関数に渡して読むようにした。引用と例の範囲がそろっていなければ止める。このためテストを
    setoka-config から setoka-core へ移し、kabosu を setoka-core の開発用の依存にした（通常の依存には入れない）。docs ゲートは原稿を
    読まず、ビルドした HTML の figcaption を見る
  - [P3] `[markdown.math]` をファイルの末尾へ移すと、テストは「lines=27-79 に直す」と案内したが、その範囲には `[site]` などが
    入るので、従うと別の検査で落ちた。求めた範囲に `[markdown]` の外の表が挟まっていれば、先に「表が一続きになっていない（間に
    [site]（74 行目）… がある）。[markdown.…] の表を [markdown] の近くへ移して一続きにしてから lines= を直す」と案内する
  - 確かめたこと: テスト 3 本（docs の照合・TOML の書き方に依らない表の範囲と一続きでないときの案内・属性の順に依らない引用と例の
    読み取り）。docs でも、例だけ属性の順と範囲を変えると止まり、実際の引用の属性の順だけを変えると通り、`[markdown.math]` を末尾へ
    移すと「一続きになっていない」で止まる
- 6 回目のレビューの指摘 1 件（PR #114）
  - [P3] docs ゲートの figcaption の照合が行の範囲を問わない形だったので、描画したキャプションの範囲が原稿と違っても通った（行番号を
    直書きしていた頃はこの照合が「キャプション＝原稿の範囲」も見ていたのを、前の回で弱めていた）。スクリプトは、原稿で
    `file="setoka.toml"` を含むフェンスの行（実際の引用と書き方の例）の `lines=` を属性の順に依らずに読み、描画したキャプションの
    範囲がすべてそれと同じかを見るようにした。範囲が `[markdown]` の表を指しているか・引用と例がそろっているかは、今までどおり
    setoka-core のテストが見る
  - 確かめたこと: 描画したキャプションだけを 27-44 に変える・キャプションを消すと止まり、原稿の属性の順を入れ替えると通る
- 7 回目のレビューの指摘 1 件（PR #114）
  - [P3] 原稿の引用と例を `lines="27-47"`（値に引用符）に変えると、setoka は正しいキャプションを作り、Rust のテストも通るのに、
    スクリプトは範囲を読めずに止まった。調べると、前の回でスクリプトに書いた原稿の読み取りは `file='setoka.toml'`（一重引用符。setoka
    は受け付けない）を通すなど、setoka の読み方と別の 2 つ目の読み取りになっていた。シェルで原稿を読む限りずれは無くならないので、
    キャプションの照合も Rust に移した。setoka-cli の結合テスト `docs_excerpt.rs` が、(1) 原稿の引用と例の範囲（`collect_include_specs`）・
    (2) その範囲が `[markdown]` の表を指していること（kabosu）・(3) docs を一時ディレクトリへ写してビルドしたときのキャプションが
    `IncludeSpec::default_title` の文言と同じこと、をまとめて見る（docs のビルドは debug で 4 秒ほど）。テストを setoka-core から
    setoka-cli へ移し、kabosu を setoka-core の開発用の依存から setoka-cli のものに移した。スクリプトからは原稿の読み取りと
    キャプションの照合を外した。verify スキルの setoka-cli のテストの行に `--test docs_excerpt` を足した
  - 確かめたこと: テスト 4 本（docs の照合とビルド・TOML の書き方に依らない表の範囲・属性の順と値の引用符に依らない読み取り・
    キャプションの取り出し）。docs では、`lines="27-47"` はテストもゲートも通り、キャプションだけを違う範囲にする（`title=` で
    作った）・例だけ範囲を変える・`[markdown.math]` を末尾へ移す、の 3 つはテストが止めた
- 8 回目のレビューの指摘 1 件（PR #114）
  - [P3] キャプションの期待値を、描画と同じ `IncludeSpec::default_title` で作っていたので、その関数が終わりの行を丸めるように
    壊れると、描画（27-44）と期待値が同じように変わって見逃した。キャプションの文字列 `パス:開始-終わり` から範囲を取り出し、
    原稿から読んだ `IncludeSpec` の `path` と `lines` と直接比べるようにした（上の 7 回目の記録の (3) はこの形に変わった）
  - 確かめたこと: 一時的に `default_title` が終わりの行を 44 に丸めるようにすると、テストが「キャプション（["setoka.toml:27-44"]）が
    原稿の引用と違う」で落ちる（確かめて戻した）。キャプションの取り出しのテストに、1 行だけの形と範囲の無い形を足した
- 工数: 小〜中

</details>

<details>
<summary>完了済み: v0.21（Phase 94〜99）の内訳</summary>

テーマは「**外部への露出 — 見つけてもらい、試せて、問い合わせられるようにする**」（6 つの Phase）。
v0.20 の策定（10-14）で決めた予定（案 B）のまま、11-15 に策定した。11-15 にユーザが次の 3 点を決めた:
名前を **setoka（せとか）へ変える**（Phase 94）/ 対象の読者は当面日本語だけ（英語に変える可能性はある。
Phase 98）/ issue は受け、PR は受け付けない（Phase 97）。v0.21.0 は 11-16 にリリースした（v0.20.0 の
利用の数の記録はリリース判定から外し、11-28 に別に足す）。

### v0.21 の方針

v0.19・v0.20 で品質側の未着手を片付けたので、外部の利用者を得る準備をする。先に名前を setoka へ
変え、互換性の約束・インストールの経路・問い合わせの受け口を用意してから、README と比較の
ページで見つけてもらう。利用者や star の数はリリース後にしか測れないので判定に入れず、測る手順と
基準値を判定にする。

以下は策定の詳細。

- 動機
  - 10-04・10-07 の見直しで 3 者が合意した順序「品質を先に片付けてから露出」の後半。v0.20 で
    「最初の利用者が当たる所」を直した
  - 外部の利用者は今も 0 人（下の「現状の確認」）。利用者を観察してから決める候補（非破壊 `init`・
    公開物の詳細な JSON・PR 検証 CI の生成）が 3 つ止まっている
  - 名前が他のプロジェクトと重なる件（10-07 見直しの F7）は、URL・crate 名・雛形に名前が増えるほど
    変えにくくなる。外部の利用者が 0 人の今がいちばん安く変えられる
- ゴール: 名前が setoka に変わっている。0.x の間の互換性の約束と
  版ごとの更新の手順が docs にある。cargo-binstall で入れられ、macOS でダウンロードしたバイナリの
  扱いが docs にある。`setoka new` の雛形が最初の 5 分の案内になっている。CONTRIBUTING と issue の
  テンプレートがあり、issue で受けるものと PR を受け付けないことが書いてある。README の冒頭で何のための
  ツールかが分かり、他のツール
  との比較と選び方のページがある。リリースごとに利用の数を記録する手順がある
- 変わるもの: 94 で名前に関わるものすべて（crate 名・バイナリ名・設定ファイル名・キャッシュの
  ディレクトリ・環境変数・Release のアーカイブ名・docs の URL・リポジトリ名。利用者には非互換）。
  95 以降は docs・README・リポジトリ直下の文書（CONTRIBUTING・`.github/ISSUE_TEMPLATE/`）・
  CLI の Cargo.toml（binstall のメタデータ）・雛形（`setoka new` の原稿。e2e と docs ゲートの grep が
  変わる）・release スキル。MSRV は据え置く。`CACHE_FORMAT_VERSION` は 94 で 34 に上げた（試験用の
  原稿の文言が変わったため）。検索の `FORMAT_VERSION` は据え置く見込み
- Phase は「94 名前を setoka に変える → 95 互換性の約束と更新の手順 → 96 インストールと最初の 5 分 →
  97 問い合わせの受け口 → 98 見つけてもらう → 99 dogfooding と利用の記録」の順
  - 94 を先頭にするのは、95 以降の docs・README・binstall のメタデータ・雛形がすべて新しい名前を
    使うため。改名は 200 を超えるファイルに及ぶので、ほかの Phase と並行させずに先に終える
  - 95 を露出より前に置くのは、最初の利用者が更新で困らないようにするため。97 の CONTRIBUTING と
    98 の README がこのページを指す
  - 96・97 を 98 より前に置くのは、見つけてもらった後に入れられない・問い合わせられない状態を
    作らないため
  - 着手時に判断点を決めてから実装する。応答が無いまま推奨案で進めた判断点は「仮決め」と PR と
    ROADMAP に書く（10-07 見直しの F2）
- 入れないもの: 10-12 レビューの R6〜R10、10-04 見直しの「長い関数」「同じ処理が 2 か所にある」
  「性能の気になる点」、10-07 見直しの E1・E3〜E6・F2・F3・F5・F6、i18n・mermaid 12 系・
  vaporetto 0.7 系・client 描画の Mermaid の check は候補に残す。PR #53 のレビューからの候補 3 つは、
  v0.21 のリリース後に利用者を観察してから判断する（前提の「互換性の方針」は 95 で用意する）
- **リリース判定**（すべて満たしたらリリースする。どれもタグの前に確かめられる）
  - 名前が setoka に変わっている（crate 名・バイナリ名・設定ファイル名・キャッシュのディレクトリ・
    環境変数・Release のアーカイブ名・docs の URL・リポジトリ名）。旧名が ROADMAP.md・ROADMAP-history.md
    の外に残っていないことを ci.yml で照合し、setoka の商標の確認の結果が記録されている（94）
  - docs に互換性の約束と更新の手順のページがあり、release スキルのリリースノートの手順がそのページを
    指している（95）
  - binstall のメタデータのアーカイブ名・バイナリの置き場が release.yml の名前と一致することを ci.yml で
    照合する（96。改名でアーカイブ名が変わり、setoka の名前のアーカイブは v0.21.0 のリリースで初めて
    できるので、binstall で実際に入れるのはリリース後に 99 で確かめる）
  - 作り直した雛形で、既存の e2e（`setoka new` → build → check）が通る（96）
  - CONTRIBUTING と issue のテンプレートがあり、PR を受け付けないことが書かれ、README と FAQ の
    「質問・不具合の報告」から辿れる（97）
  - README と比較のページの要点を ci.yml の docs ゲートで照合する（98）
  - ソースで入れた今のブランチの setoka で、作り直した雛形から build・check・preview まで通る（99 の
    タグの前の確認。binstall とアーカイブで v0.21.0 を通すのはリリース後）
  - release スキルに利用の数を記録する手順がある（99）。v0.20.0 の基準値の記録は、11-16 にユーザが判定から外した
    （ダウンロード数は版ごとに数えるので v0.21.0 を先に出しても変わらない。11-28 に別に足し、告知はその後にする）
  - 仮決めのままの判断点が無い（残すならリリースノートに書く）
  - star・issue・ダウンロード数などの外部の反応は判定に入れない（リリース後の観察。下の「ユーザの作業」）
- **ユーザの作業**

  | 作業 | Phase | 時期 |
  | --- | --- | --- |
  | ~~setoka の商標を確かめる~~（11-15 に済み。登録なし） | 94 | 94 の着手前 |
  | ~~GitHub のリポジトリ名を setoka に変える~~（11-15 に済み） | 94 | 94 の着手時 |
  | 手元のディレクトリ名と Claude Code のメモリのディレクトリを移す | 94 | 94 のマージ後 |
  | 開発コンテナを作り直す（イメージ・コンテナ・volume の名前が変わる。古いものは消してよい） | 94 | 94 のマージ後 |
  | 各 Phase の判断点を決める | 94〜99 | 着手時 |
  | ~~macOS でブラウザからダウンロードしたバイナリが Gatekeeper に止められるか確かめる~~（11-15 に済み。止められる） | 96 | 96 の着手時 |
  | PR の作成を collaborator だけに制限する（Settings の General、または `gh api --method PATCH repos/ai-implementer/setoka -f pull_request_creation_policy=collaborators_only`） | 97 | 97 のマージ後 |
  | リポジトリの description・topics・homepage を設定する（文案は 98 で用意する） | 98 | 98 のマージ後 |
  | 告知（記事・SNS 等。場所と時期を決める） | 99 | リリース後 |
  | リリースの 14 日後に利用の数を記録する（手順は 99 で release スキルに足す） | 99 | リリース後 |

- **時間が足りなければ v0.22 へ移すもの**: 98 の比較の相手を 2 つに減らす / 97 の行動規範（どちらも不要になった:
  比べる相手は mdBook だけ・行動規範のファイルは置かない）。96 の雛形の
  原稿の作り直しは移さない（露出の後に初めての利用者が最初に見る画面なので。判定の「作り直した雛形で
  e2e が通る」もこれを前提にしている）
- **v0.22 の予定**: 未定。v0.21 のリリース後に利用者の導入を観察し、PR #53 のレビューからの候補
  （非破壊 `init`・公開物の詳細な JSON・PR 検証 CI の生成）を、観察で多かった止まり方の順に扱うか
  決める。利用者が来なければ、保守の仕組み（v0.20 の策定時のテーマの案 C）を候補にする

### 現状の確認（11-15）

- 利用の状況（`gh api`）: star・fork・issue は 0。直近 14 日の閲覧は 73 回・1 人で、参照元は
  github.com の 2 回だけ。Release の各アーカイブのダウンロードは v0.19.0〜v0.20.0 とも 2 回
  （v0.19.1 の Linux 版だけ 3 回。SHA256SUMS は 1 回）。1 回は release.yml の publish-release が
  SHA256SUMS を作るための取得（`.github/workflows/release.yml` の `gh release download`）。10-14 には
  v0.19.0 が 1 回だったので、もう 1 回は 10-14 以降に 4 つのアーカイブがそろって 1 回ずつ取得された分で、
  誰の取得かは**未確認**（このリポジトリのワークフローで Release を取得するのは release.yml だけ）
- 見つけてもらう所: リポジトリの description・topics・homepage は空、Discussions は無効
  （`gh repo view`）。README（109 行）と docs は日本語だけ
- 入れ方: Release のアーカイブを手で置くか、`cargo install --locked --git … --tag vX.Y.Z yuzu-cli`
  （README・`docs/content/guide/install.md`）。crates.io の `yuzu` は別のプロジェクト（言語モデルを
  使う CLI。版は 0.1.0-rc.1 だけで、バイナリ名も `yuzu`。crates.io の API で確認）。`cargo install yuzu`
  に版を付ければ別物が入り、同じ名前のバイナリがぶつかる（版を付けないときの cargo・cargo-binstall の
  動作は**未確認**）。cargo-binstall には `--git`（crates.io を探さずにリポジトリを clone して、その
  Cargo.toml を読む）と `--manifest-path` がある（cargo-binstall のソースの引数定義で確認）
- 受け口: `SECURITY.md` はある。CONTRIBUTING・CODE_OF_CONDUCT・issue / PR のテンプレート・CHANGELOG は
  無い。ラベルは既定のまま。main にブランチ保護も ruleset も無い（`gh api`）
- 互換性: docs に互換性の約束と更新の手順のページは無い。リリースノートは v0.20.0 から「概要 → 詳細 →
  非互換と注意」の順で、非互換は最後の節にまとまっている（10-04 見直しの「リリースノートを利用者への
  影響と内部に分ける」はおおむね済んでいる）
- v0.20 で v0.21 へ移したもの: 雛形の原稿の作り直し（Phase 91 → 96）・「他のツールとの違い」の続きの
  名前を出した比較と選び方（Phase 91 → 98）・Admonition のラベル（Phase 90 → 候補の i18n）・CLI の e2e を
  Windows で実行する（Phase 87 → その他の候補）

### 94 名前を setoka に変える ✅

**概要**: 名前を yuzu から setoka（せとか）へ変える（10-07 見直しの F7。11-15 にユーザが決めた）。
crate 名・バイナリ名・設定ファイル名・キャッシュのディレクトリ・環境変数・Release のアーカイブ名・
docs の URL・リポジトリ名をまとめて変える。利用者はユーザだけなので、旧 URL の転送や旧名の
ファイルの互換の読み込みは作らない。

- 決めた理由（11-15）
  - crates.io の `yuzu` は言語モデルを使う別の CLI（バイナリ名も `yuzu`）で、`cargo install yuzu` が
    使えず、本体の crates.io 公開も止まっている。GitHub でリポジトリ名に yuzu を含むものは約 2,850 件で、
    上位は Switch エミュレータの関連（10-07）
  - 柑橘の名前を crates.io・PyPI・npm・Homebrew・GitHub で調べた。setoka はすべて空き（GitHub は
    21 件ですべて 0★）で、`-kan` で終わらないので mikan・tankan と紛れない
  - 外した候補: hassaku（GitHub の 1 位が Switch 2 エミュレータ）・sudachi（日本語の形態素解析器と
    重なる）・kiyomi・dekopon・kumquat・pomelo・citron・harumi（crates.io で取得済み）・iyokan・ponkan・
    kinkan・natsumikan（`-kan` で終わる）・daidai（同名の大きなリポジトリがある）
- 現状（11-15）: 追跡しているファイルのうち 224 個に yuzu が 2,733 回出る。利用者に見える名前は
  バイナリ `yuzu`・crate `yuzu-*` の 7 つ（ディレクトリ名も）・`yuzu.toml`・`.yuzu/`・dist の `__yuzu/`・
  テーマの保存キー `yuzu-theme`・`<meta name="generator">`・Release のアーカイブ名
  `yuzu-v{版}-{ターゲット}`・雛形 deploy.yml の `YUZU_VERSION`・開発コンテナの `YUZU_CONTAINER_*`・
  docs の URL `https://ai.implementer.net/yuzu/`・リポジトリ `ai-implementer/yuzu`。docs の URL の
  ドメインは org の `ai-implementer.github.io` リポジトリの CNAME で決まる（10-07 に確認）が、
  保有者と更新期限の記録は無い
- 決定（11-15。ユーザが決めた）
  - 商標: J-PlatPat で setoka の登録は無かった（ユーザが確認）
  - 利用者はユーザだけなので、改名に伴う他の人への手当てはしない: 旧 URL `/yuzu/` の転送ページは
    置かない / 旧名の設定ファイルの互換の読み込みも、見つけたときの案内も作らない（手元の原稿は
    ユーザが名前を変える）/ 95 の互換性のページに改名の移行手順は書かない（リリースノートに 1 行）/
    ドメインの保有者・更新日の記録（10-07 見直しの F8）は v0.21 では扱わない（候補に戻した）
  - crates.io の `setoka` は v0.21 では取らない（中身の無い名前の確保は crates.io が避けるよう
    求めている。本体の公開は候補「setoka 本体の crates.io 公開」）
  - GitHub のリポジトリ名は着手時にユーザが変える。手元のディレクトリ名とメモリの移動、開発コンテナの
    作り直しはマージ後にユーザが行う（上の「ユーザの作業」）
  - PR は 1 つ
- やったこと
  - ファイルの移動: `crates/yuzu-*` → `crates/setoka-*`（7 つ）・`docs/setoka.toml`・ロゴ
    （`setoka-logo.svg`）・雛形の `setoka.toml`・テストの試験用プロジェクトの `setoka.toml`
  - 置き換え: 追跡しているテキストのファイルの yuzu / Yuzu / YUZU を setoka / Setoka / SETOKA に
    （crate 名・`setoka_core` 等の識別子・バイナリ名・`setoka.toml`・`.setoka/`・dist の `__setoka/`・
    テーマの保存キー・`SETOKA_VERSION`・開発コンテナの `SETOKA_CONTAINER_*`・Release のアーカイブ名・
    URL・文書・テスト名）。ROADMAP-history.md は書き換えない
  - 旧名そのものについて書いた文は手で直した（CLAUDE.md と `publish-crate` スキルの「名前が
    別プロジェクトに取得済み」、mikan の旧名 `…-index-format` の注記）
  - 検索 wasm を作り直した（`scripts/build-search-wasm.sh` がハッシュする自身の中のパスが変わるため）。
    mikan-wasm の公開クラスは名前に依らない `MikanSearch` にした。OPFS のキャッシュのディレクトリ名も
    `setoka-search` に変わる。エクスポートの名前が全部変わるので、ブラウザのキャッシュに古い
    `search_bg.wasm` が残ると新しい `search.js` と合わない（CLAUDE.md「検索インデックスと wasm」の注意）。
    利用者はユーザだけなので受け入れた
  - `CACHE_FORMAT_VERSION` を 34 に上げた。生成の規則は同じで、キャッシュの指紋が変わったのは試験用の
    プロジェクトの原稿のコードブロックの文言が変わったため（原稿の文言だけを戻すと指紋が前の値に戻る
    ことを確かめた）
  - ci.yml に旧名の照合（`old name`）を足した。ROADMAP.md と ROADMAP-history.md の外で旧名が出る・
    旧名を含むファイル名があると落ちる。verify スキルにも写した
- 確かめたこと（11-15）
  - リポジトリ名の変更の後、github.com の旧 URL（リポジトリ・Release のダウンロード）は新しい名前へ
    301 で転送される。Pages の `/yuzu/` は 404、`/setoka/` は 200（中身は v0.21.0 で出し直すまで
    `/yuzu/` を前提にした v0.20 の docs）
  - Cargo.lock の差分は 7 crate の改名だけ（crate と版の集合を照合）。テーマの vendor の第三者
    ライセンスの通知は、作り直した結果と置き換えた結果が同じ
- 共有カードの画像（`docs/public/images/og.png`）の作り直し: 前の画像には「yuzu」の文字が絵として
  入っていた（grep では見つからない）。前回（Phase 80）と同じく SVG を手で描き、文字を setoka にした。
  元の SVG は今回から `docs/images-src/og.svg` に置く（前回は残さなかった。content・public の外なので
  dist には出ない）。PNG への書き出しは使い捨ての resvg 0.50.0（ユーザの許可を得て入れた）
- 確かめたこと（11-15。ユーザ）: ブラウザで、検索の結果が出る・配色の選択が再読み込み後も残る・サイドバーの
  位置が残る・`setoka dev` のライブリロード。検索 wasm の公開クラス名と保存キーが変わったので、ネイティブの
  `setoka search` では確かめられない部分
- 工数: 大

### 95 互換性の約束と更新の手順 ✅

**概要**: 0.x の間に何を変えうるか（設定キー・URL・`--format json`・テーマの上書き）と、非互換の
知らせ方を docs の 1 ページにまとめ、新しい版に上げる手順もそこに置く（10-04 見直しの「0.x の互換性
方針・CHANGELOG・アップグレードガイドが無い」）。主な判断点は CHANGELOG.md を置くか。

- 現状: パッチ版の v0.10.1 に非互換の変更が入っていた。v0.14 の JSONC → TOML の移行の手順は
  リリースノートにしかない。版ごとの要約は ROADMAP-history.md・リリースノート・ROADMAP.md の
  「これまでのリリース」の 3 か所にある
- 決定（11-15。ユーザが判断点をすべて推奨案で決めた）
  - CHANGELOG.md は置かない。版ごとの変更の記録はリリースノート
  - `--format json` の出力（`check` / `lint` / `search`）を約束の対象にする。キーは足すことがあるが、
    マイナー版でも消さない・改名しない（CLI リファレンスにあった記述を約束として載せた）
  - パッチ版には、不具合の修正で出力が変わるものは入れてよい（「非互換と注意」に書く）。設定キー・
    コマンドとフラグ・`--format json` のキー・診断ルールの名前の削除や改名はしない
  - 過去の版の更新手順（v0.14 の TOML 化・v0.20 の frontmatter）は書かない。新しい利用者は v0.21 から
    入るので使う人がいない。過去の手順は各版のリリースノートに残っている。ページには、どの版でも
    同じ更新の手順を書く（計画からの変更）
- やったこと
  - docs に「互換性と更新」（`docs/content/reference/compatibility.md`）を足した: 版の付け方・非互換の
    知らせ方・約束の対象（設定キー・コマンドとフラグ・終了コード・`--format json`・診断ルールの名前・
    frontmatter・出力の URL）・約束しないもの（デフォルトテーマの中身・メッセージの文言・キャッシュと
    検索の索引の形式・MSRV・本体の Rust の API）・新しい版に上げる手順
  - リファレンスの目次・CLI リファレンスの JSON の節・見た目の調整（テーマの上書き）・配信とデプロイ
    （`SETOKA_VERSION`）からリンクした
  - `release` スキルのタグの本文を「概要 → 詳細 → 非互換と注意」の雛形にし、非互換と注意に書くものと
    パッチ版の決まりを足した。CLAUDE.md の「リリース手順」に互換性の約束の 1 項目を足した
  - ci.yml の docs ゲートと verify スキルに、ページの 2 つの節の照合を足した
- 工数: 小

### 96 インストールと最初の 5 分 ✅

**概要**: 手で置く・ソースから入れるの 2 通りに cargo-binstall を足し、macOS でブラウザから
ダウンロードしたバイナリの扱いを docs に書く（10-04 見直しの「macOS バイナリが未署名・未公証」の
説明だけ）。`setoka new` の雛形の原稿を、機能の一覧から最初の 5 分の案内に作り直す（v0.20 Phase 91 から
移した）。

- 現状: 上の「現状の確認」の「入れ方」。macOS のバイナリは未署名・未公証で、ブラウザで
  ダウンロードしたアーカイブから取り出したバイナリが Gatekeeper に止められるかは**未確認**（curl で
  取得すると quarantine 属性は付かない見込み）。雛形の原稿は機能のカタログ（10-04 見直しの
  「細かな分かりにくさ」）
- 決定（11-15。ユーザが判断点をすべて推奨案で決めた）
  - binstall は quickinstall（第三者のビルド）を止める。ユーザは「アーカイブが無ければこのリポジトリの
    ソースからビルドする」という説明で compile を残す案を選んだが、その説明は誤りだった（PR #93 の
    レビューで判明）。binstall の compile は `cargo install setoka-cli --version …` を crates.io に対して
    実行し、`--git` を渡さない（dry-run で確認）。今は失敗し、crates.io に同じ名前の crate が出ればそれが
    入るので、compile も止めた（`disabled-strategies = ["quick-install", "compile"]`）。アーカイブを配って
    いないターゲットでは binstall は止まり、docs の `cargo install --git … --tag` を案内する
  - 雛形は「案内」と「記法の例」に分ける。トップページは最初の 5 分（起動・書き換え・ページの追加・
    確認・公開）、はじめには書くときの要点（ページの並び・リンクと画像・品質チェック・公開）だけにし、
    機能の一覧は記法の例（`content/guide/examples.md`。要らなければ消せる）に移す
  - Homebrew の tap・インストールスクリプト・署名と公証は入れない。Gatekeeper の説明だけ書く
- 確かめたこと（11-15）
  - cargo-binstall 1.21.1 の既定の取得順は crate のメタデータ → quickinstall → compile（crates.io の crate を `cargo install`）で、
    Cargo.toml の `disabled-strategies` で止められる（`cargo binstall --help`）
  - 足したメタデータで binstall が探す URL は `…/releases/download/v0.20.0/setoka-v0.20.0-x86_64-unknown-linux-gnu.tar.gz`
    で、release.yml のアーカイブ名と同じ。名前だけ v0.20.0 の yuzu のアーカイブに差し替えた dry-run で、
    Linux・Windows（zip）・macOS のどれも展開して `setoka` を置けることを確かめた
- やったこと
  - setoka-cli の Cargo.toml に `[package.metadata.binstall]`（`pkg-url`・`bin-dir`・`pkg-fmt`・
    Windows の zip の上書き・`disabled-strategies`）
  - ci.yml に `binstall metadata`（アーカイブの名前・形式・中の配置と、Windows のターゲットの上書きを
    release.yml と照合する）
  - docs のインストールを 3 通り（アーカイブ・cargo-binstall・ソース）に分け、SHA256SUMS で照合する手順を
    書いた。README のクイックスタートにも binstall を足した
  - 雛形を作り直した（トップページ 126 行 → 31 行、はじめに 486 行 → 89 行、記法の例 478 行を新設）。
    CI の e2e のうち記法の実例を照合していた 5 行の照合先を記法の例のページにした。docs の構成図にも足した
  - ci.yml の docs ゲートと verify スキルに、インストールの binstall の節の照合を足した
- Gatekeeper（11-15。ユーザが macOS 27.2.1 の実機で確かめた）: ブラウザで取った v0.20.0 のアーカイブを tar で
  展開したバイナリには `com.apple.quarantine` が付き、最初の実行はダイアログで止められた。`xattr -d
  com.apple.quarantine` の後は実行できた。docs のインストール（アーカイブを置く）と FAQ に、SHA256SUMS で
  照合してから属性を外す手順を書き、ci.yml の docs ゲートと verify スキルに FAQ の節の照合を足した
- PR #93 のレビュー指摘（11-15）
  - [P2] `--git` は clone した main の Cargo.toml の版でアーカイブを探し、最新のリリースを選ばない。版を
    exact pin（`setoka-cli@=X.Y.Z`）で付けるとその版の URL になることを dry-run で確かめ、docs と README の
    手順を `@=X.Y.Z` 付きにした。版を付けないときの動き（リリースの準備中は止まることがある）も書いた
  - [P3] `binstall metadata` が Windows の上書きの節の有無しか見ていなかった。Cargo.toml を節ごとに読み、
    基本の節の 4 つの値と、Windows のターゲットごとの `pkg-fmt = "zip"` を照合するように直した。上書きの
    節を残して `pkg-fmt` を消す・`tgz` に変える・compile を止めない、のどれでも落ちることを確かめた
- 工数: 中

### 97 問い合わせの受け口 ✅

**概要**: 不具合と要望は issue で受け、PR は受け付けないと書く（11-15 にユーザが決めた）。
CONTRIBUTING.md と issue のテンプレート（不具合・要望）を置き、README と FAQ から辿れるようにする
（10-04 見直しの「外部からの貢献の受け口が無い」）。

- 決めたこと（11-15。ユーザが決めた）: issue は受ける。PR は受け付けない。PR を受けないので、
  main の保護（必須チェック）と release スキルの「バンプを main へ直接 push」の衝突（10-07 見直しの F3）は
  v0.21 では起きない
- 現状: 上の「現状の確認」の「受け口」。FAQ の最後に「質問・不具合の報告」の節がある。crates.io の
  owner と org のメンバーは 1 人（10-04 見直しの「権限と知識が 1 人に集中している」）
- 決定（11-15。ユーザが判断点をすべて推奨案で決めた）
  - PR の作成は GitHub の設定で collaborator だけに制限する（`pull_request_creation_policy=collaborators_only`。
    2026-02 に足された設定で、API の値は 11-15 に `all` だった。dependabot は collaborator 扱いで PR を
    作れる）。設定の変更はユーザの作業。制限するので PR のテンプレートは置かない
  - 行動規範のファイルは置かず、CONTRIBUTING に「やり取りの決まり」を数行だけ書く
  - Discussions は有効にしない。質問も issue で受ける
  - 英語の issue も受けると書く（返信は日本語になることがある）
- やったこと
  - `CONTRIBUTING.md`: issue で受けるもの・不具合の報告に添えるもの・PR を受け付けない理由（fork して
    手元で直すのはライセンスの範囲で自由）・脆弱性は SECURITY.md へ・やり取りの決まり
  - `.github/ISSUE_TEMPLATE/`: 不具合（`bug.yml`）・要望（`feature.yml`）・質問と docs の誤り
    （`question.yml`）の issue フォームと、`config.yml`（空の issue を止め、脆弱性の非公開報告と docs への
    リンク）。ラベルは GitHub の既定の bug・enhancement・question を使う。YAML は setoka の YAML の読み込み
    （jsonschema ブロック）で構文を確かめた
  - FAQ の「質問・不具合の報告」・README・SECURITY.md から CONTRIBUTING とテンプレートの選択画面へ
    リンクした
  - ci.yml の docs ゲートと verify スキルに、FAQ の文言と CONTRIBUTING・`config.yml` の有無の照合を足した
- 工数: 小

### 98 見つけてもらう ✅

**概要**: 初めて見た人が「何のためのツールで、自分に合うか」を判断できるようにする。README の冒頭に
想定する利用者を書き、他のツールとの比較と選び方のページを docs に足す（10-04 見直しの「外部への
露出が無い」。v0.20 Phase 91 の「他のツールとの違い」の続き）。対象の読者は当面日本語だけ（11-15 に
ユーザが決めた。英語に変える可能性はある）。主な判断点は比較のページに他のツールの名前を出すか。

- 決めたこと（11-15。ユーザが決めた）: 対象の読者は当面日本語だけ。README・docs・リポジトリの説明は
  日本語で書く。英語に変える可能性があるので、英語の docs と `theme.strings`（i18n）は候補に残す
- 現状: 上の「現状の確認」の「見つけてもらう所」。`docs/content/guide/migrate.md`（他のツールとの
  違い）は、他のツールの名前を出さずに書き方の違いをまとめたページ
- 決定（11-16。ユーザが決めた）
  - README の冒頭に、何のためのツールかと docs が日本語だけであることを英語で 2 行書く（推奨案）
  - 比較のページには他のツールの名前を出す。比べた版と日付を書き、公式の docs とソースで確かめたこと
    だけを書く（推奨案）
  - 比べる相手は **mdBook だけ**（候補の MkDocs・VitePress・Docusaurus は入れない）
- 確かめたこと（11-16。mdBook v0.5.4 = 2026-07-06 のリリース）
  - 検索の索引は空白と `-` で語を区切り（英語向け）、80 バイトを超える語は捨てる
    （`crates/mdbook-html/src/html_handlebars/search.rs` の `MAX_WORD_LENGTH_TO_INDEX`）。日本語は 1 文字
    3 バイトなので、空白なしで 27 文字以上続く日本語は索引に入らない。検索の設定に言語の項目は無い
  - ナビは `SUMMARY.md` に書く。ハイライトは Highlight.js、数式は MathJax（既定は無効）。注意書きと
    定義リストは本体にある。Mermaid（mdbook-mermaid）・リンク検査（mdbook-linkcheck）・多言語
    （mdbook-i18n-helpers）は第三者のプラグイン（mdBook の wiki）。内蔵のコマンドは init・build・
    watch・serve・test・clean・completions
- やったこと
  - docs に「mdBook との比較」（`docs/content/guide/compare.md`）を足した: どちらが合うか（setoka が
    合う場合・mdBook が合う場合）と、機能の違いの表（各行に出典のリンク）。ガイドの「他のツールとの違い」の
    次に置き、後ろの 11 ページの `order` を 1 つずつずらした。「他のツールとの違い」からリンクした
  - README の冒頭に想定する利用者（日本語で設計書や社内のドキュメントを書く人とチーム）と英語の 2 行を
    足し、ドキュメントの表に比較のページを足した
  - ci.yml の docs ゲートと verify スキルに、比較のページの節と比べた版の照合を足した
  - リポジトリの説明の文案（設定はユーザの作業。homepage は v0.21.0 で docs を出し直してからがよい）:
    - description: `Markdown の設計書を静的な HTML サイトにする Rust 製のツール。日本語の全文検索と表記ゆれの検査を内蔵`
    - homepage: `https://ai.implementer.net/setoka/`
    - topics: `static-site-generator`・`documentation`・`documentation-generator`・`markdown`・`rust`・
      `japanese`・`full-text-search`・`mermaid`
- 工数: 中

### 99 dogfooding と利用の記録 ✅

**概要**: 初めての人の手順（README → インストール → `setoka new` → build → deploy）を、何も入って
いない環境で通して確かめる。リリースごとに利用の数を記録する手順を release スキルに足し、v0.20.0 の
基準値を記録する（10-07 見直しの F1）。

- 現状: 利用の数は見直しのたびに `gh api` で測っているだけで、リリースごとの記録が無い。閲覧数は
  直近 14 日の窓なので、測った日で値が変わる
- 決定（11-16。ユーザが判断点をすべて推奨案で決めた）
  - 記録の置き場は ROADMAP-history.md の「利用の記録」の表（版ごとに 1 行）
  - リリース後に見つかった不具合の件数も同じ行に記録する（10-07 見直しの F5 の一部）
  - 告知の場所と時期はリリース後に決める（ユーザの作業）
- やったこと（11-16）
  - タグの前の通しの確認: main（a3273db）のソースを `cargo install --locked --git … --branch main` で
    別の場所に入れ、雛形のトップページの「最初の 5 分」の手順をそのまま実行した。`setoka dev` で表示・
    原稿の書き換えの反映・ページの追加・`setoka check`・`build`・`preview`（各ページ・検索の資産が 200、
    無いページは 404）・`setoka search` まで通った
  - 気付いたこと: main から入れた setoka（版はまだ 0.20.0）で作った雛形の deploy.yml は
    `setoka-v0.20.0-…` のアーカイブを取りに行くが、v0.20.0 のアーカイブは yuzu の名前なので、v0.21.0 を
    出すまでは公開に失敗する（リリース前だけの状態。バンプの後は v0.21.0 を取りに行く）
  - ROADMAP-history.md に「利用の記録」の表と、各列の数え方を足した
  - `release` スキルに「5. リリースの 14 日後に利用の数を記録する」（コマンド・自分の確認で取った分の
    扱い・不具合の数え方）を足した。コマンドは v0.20.0 で試した（11-16 の時点でダウンロード 9。Phase 96 の
    binstall の dry-run と Gatekeeper の確認で取った分を含む）
- PR #96 のレビュー指摘（11-16）: issue の件数を `gh issue list` の結果の数で数えていたが、既定で 30 件までしか
  取らないので 31 件以上でも 30 になる。検索 API の `total_count` で数えるように直した（このリポジトリの PR で
  `gh pr list` の既定が 30・`total_count` が 96 になることを確かめた）
- 残り（リリース後に行う。ROADMAP.md の「v0.21 のリリース後の残り」へ移した）
  - 11-28: v0.20.0 の行を記録する（リリースの 14 日後。11-16 にユーザがリリース判定から外し、v0.21.0 は先に出すと決めた）
  - リリース後: binstall と Release のアーカイブで v0.21.0 を入れて雛形から通す。リポジトリの homepage を
    設定する。告知の場所と時期を決める
- 工数: 小

### v0.21 のリリース後（11-17。ユーザが決めた）

リリース後に予定していた作業は、どれも当面しない。利用者は今のところユーザだけで、個人で使う。

- 利用の数の記録（v0.20.0・v0.21.0 とも）はしない。`release` スキルの手順 5 は任意にした
- binstall と Release のアーカイブでの通しの確認は、ユーザが使うときに入れられれば十分とする
- リポジトリの description・topics・homepage は設定済み
- 告知は当面しない

</details>

<details>
<summary>完了済み: v0.20（Phase 87〜93）の内訳</summary>

テーマは「**最初の利用者が当たる所を直し、検証の穴を埋める**」。10-14 に未着手の 40 件と候補を
一覧にし、テーマの案（A 最初の利用者 / B 外部への露出 / C 保守の仕組み）からユーザが「A を中心に、
C から CI の穴と fuzz だけを取り込む」案を選んで、7 つの Phase で消化した。リリース判定 6 項目は
すべて満たした（11-14）。途中で dependabot の PR の勧告・依存の更新（#77〜#79）と、Rust 1.100 の
clippy への追随を挟んだ。`CACHE_FORMAT_VERSION` は 24 → 33。以下は計画と各 Phase の記録を、
「現在」の節からそのまま移したもの。


**v0.19.1 まで公開済み**。kabosu 0.2.0 / tankan 0.2.1 / mikan 0.2.2 は crates.io で公開済み
（yuzu のリリースとは非同期。kabosu の publish 前に fuzz を実行する規律は CLAUDE.md にある）。

次は **v0.20**（テーマ「**最初の利用者が当たる所を直し、検証の穴を埋める**」）を 7 つの
Phase で進める。10-14 に未着手の 40 件と候補を一覧にして現状を確かめ直し、テーマの案
（A 最初の利用者 / B 外部への露出 / C 保守の仕組み）からユーザが「A を中心に、C から CI の
穴と fuzz だけを取り込む」案を選んだ。B（外部への露出）は v0.21 の予定にする。

### v0.20 の方針

利用者は今も 0 人なので、最初に来た人が自分の docs サイトと原稿で当たる所（frontmatter の
誤りの表示・検索の順位・読者側の UI・他ツールとの違い）を先に直す。あわせて、配布している
macOS・Windows のバイナリが CI でテストされていない穴と、fuzz が手動の kabosu だけの穴を埋める。

以下は策定の詳細。

- 動機
  - 10-04・10-07 の見直しで 3 者が合意した順序は「品質を先に片付けてから露出」。v0.19 で
    配布物と第一印象を扱ったが、利用者に見える未着手が残っている（下の「現状の確認」）
  - 10-12 に frontmatter を読む serde_yaml_ng の依存（unsafe-libyaml）にメンテナンス終了の
    勧告が出て、`deny.toml` で除外した（f37cf4a）。置き換えは frontmatter のエラー文言の
    改善と同じ箇所を触るので、一緒に行えば除外を外せる
  - 配布しているのは 4 ターゲットなのに、テストは Linux だけ。fuzz は v0.18 Phase 77 で
    tankan の不具合 2 件を 90 秒以内に見つけたが、定期実行が無く対象も kabosu だけ
- ゴール: frontmatter の書き間違いが日本語・ファイル上の行・全件で出て、勧告の除外が外れて
  いる。docs で「設定」と検索すると、読者のブラウザでも設定のページが上位に出る。favicon・
  フッター・ヘッダーのリンクを設定で足せて、読者側の UI の穴（検索欄・文言）が埋まっている。
  既存の Markdown を持ち込んだ人が黙って壊れたサイトを出さず、他ツールから来た人が違いを
  1 ページで読める。Windows・macOS で `cargo test` が CI で通り、fuzz が定期的に実行されて
  mikan・tankan がハング・メモリ超過で止まらない
- 変わるもの: frontmatter の読み込み（YAML パーサ）・検索のスコア（wasm 側）・テーマ
  （テンプレート・CSS・JS。スナップショットが変わる）・設定キー（見た目・`search: false`）・
  docs・CI。`CACHE_FORMAT_VERSION` は 88（frontmatter の読み方）・89（frontmatter の
  `search`）・91 の PR (1)（描画される href が変わるなら）で上がる見込み。検索インデックスの `FORMAT_VERSION` は据え置く（スコアの計算を
  wasm 側に置けば、新しい manifest と古い wasm の組でも壊れない）。MSRV は 88 の判断点
- Phase は「87 Windows・macOS のテスト → 88 frontmatter の読み込み → 89 検索の順位 →
  90 読者側の UI と見た目の設定 → 91 既存の原稿から始める人・他のツールから来た人へ → 92 fuzz →
  93 dogfooding と整理」の順
  - 87 を先頭にするのは、以後の Phase の PR を Windows・macOS でもテストするため（落ちる件数が
    分からないので、早く知るほうがよい）
  - 88 を 89 より前に置くのは、勧告の除外を早く外すため（どちらも `CACHE_FORMAT_VERSION` を
    上げる見込み）
  - 91 の docs は 90 で足す設定キーを書くので 90 の後。92 は利用者に見えないので後ろ
  - 着手時に判断点を決めてから実装する。応答が無いまま推奨案で進めた判断点は「仮決め」と
    PR と ROADMAP に書く（10-07 見直しの F2）
- 10-14 に PR #53 のレビュー指摘（延期候補とリリース判定の食い違い・favicon の判定の循環）と
  追加機能の提案を、3 つの人格（計画の一貫性と検証の手順を見る「整合派」・初めての利用者の
  導入経路を見る「導入派」・1 人で保守する範囲と戻せない決定を見る「範囲派」）で 2 巡協議し、
  リリース判定・延期候補・Phase 89・91・92 を直した。提案された機能（既存 Markdown 向けの
  `init`・公開物の詳細な JSON・PR 検証 CI の生成）は判定に入れず、最初の外部利用者を観察して
  から判断する候補にした（「v0.21 以降の候補」）。同じ日の再レビュー（検索資産の照合に同梱の
  JS が入っていない）も同じ 3 人格で 2 巡協議し、照合の対象・トップページの警告の条件・公開物の
  要約・fuzz の受け入れ条件を具体的にした
- **リリース判定**（すべて満たしたらリリースする。どれもタグの前に確かめられる）
  - `deny.toml` から RUSTSEC-2024-0449 の除外が外れ、deps.yml が成功している
  - タグを打つコミットで、ci.yml の Windows と macOS の `cargo test` が通っている
  - docs で「設定」と検索して、URL が `/reference/config/` で始まる結果が上位 3 件に入る
    （ci.yml の docs ゲートで照合する。照合はネイティブの `yuzu search` なので、コミットした
    検索 wasm と同梱の JS が今のソースから作られていることも 89 で足す照合で確かめる）
  - `--base-url` 付きで作った docs の dist で、`rel="icon"` の href が base の下を指し、その
    ファイルが dist にある（ci.yml で照合する。公開サイトはタグの後に更新されるので、公開 URL
    の確認はリリース後の作業にして判定には入れない）
  - fuzz.yml に定期実行（schedule）があり、定期実行と同じ秒数の手動実行で、mikan の対象が
    成功し、tankan の対象が指定した秒数を最後まで実行して、ハング（`timeout-*`）・メモリ超過
    （`oom-*`）の artifact が 0 件。tankan の panic（`crash-*`）が残るなら件数をリリースノートに
    書く（panic は yuzu が回収してクライアント描画に切り替える）。panic を受け流して最後まで
    実行できない（92 の判断点）なら、tankan の対象を定期実行から外してリリースノートに書く
  - 仮決めのままの判断点が無い（残すならリリースノートに書く）
- **ユーザの作業**

  | 作業 | Phase | 時期 |
  | --- | --- | --- |
  | 各 Phase の判断点を決める | 87〜93 | 着手時 |
  | Windows・macOS のランナーの料金を確かめる（PR ごとに実行してよいか） | 87 | 87 の着手時 |
  | 検索 wasm を作り直した後に、ブラウザで「設定」の順位を確かめる | 89 | 89 のマージ前 |
  | 手元の preview での確認（favicon・フッター・キーボード操作・検索欄。iOS は可能なら） | 90 | 90 のマージ前 |
  | tankan / mikan のパッチ版を crates.io へ publish（92 で直した場合。`cargo login` が要る） | 92 | 92 のマージ後 |
  | 公開サイトの favicon を確かめる | 90 | リリース後 |
  | 名前「yuzu」の調査（商標・区別のための副名を付けるか。10-07 見直しの F7） | v0.21 の準備 | v0.20 の期間中 |

- **時間が足りなければ v0.21 へ移すもの**: 87 の Windows での CLI の e2e / 90 の Admonition の
  ラベルとテーマ切替の 3 状態 / 91 の雛形の原稿の作り直し / 92 で tankan に見つかった panic の
  修正（判定のとおりリリースノートに書く）/ 93 の R5
- **v0.21 の予定**: 外部への露出（テーマの案 B）。F7 の結論を受けて、英語の README・他ツールとの
  比較・cargo-binstall のメタデータ・互換性の方針と CHANGELOG・CONTRIBUTING・リリースごとの
  利用数の記録を扱う（10-04 見直しの「外部への露出」「外部からの貢献の受け口」「0.x の互換性方針」、
  10-07 見直しの F1）

### 現状の確認（10-14）

- 利用の状況: Release の各アセットのダウンロードは v0.18.0・v0.19.0・v0.19.1 とも 1 回ずつで、
  release.yml 自身が SHA256SUMS を作るために取得した分（v0.18.1 の Linux 版だけ 3 回）。
  直近 14 日の閲覧は 327 回・2 人。star・fork・issue は 0。clone の数（14 日で 1,045 回）は
  Actions の checkout を含むので、利用の指標には使えない
- 未着手のうち、ファイルや公開サイトで確かめられるものを見直した
  - 解消していた: 10-04「依存とビルド設定」の yuzu-index の build.rs（Phase 81 で付いた）と
    sha2 の 2 版（0.11.0 だけになった）。10-04「運用文書の古い記述」の release スキルの記述
  - 再現した: D2（「設定」の 1 位は同義語の設定例でスコア 7.29、設定のページは上位 3 件に
    入らない）/ D8（docs サイトの `/yuzu/favicon.ico` が 404、テンプレートに `rel="icon"` が
    無い）/ D10（ヘッダーの検索欄に `aria-label` が無い・docs に「Cmd+K」の表記）/ D11
    （「（コンソール参照）」）/ B8（`markdown/glossary.rs:168` が `## {term}` を生のまま埋める）/
    雛形のページ数が build 5・検索 4・check 3 / R7 の否定のフィルタは 42 か所 / E4 の手書きの
    `/` 区切りは 11 か所
  - 再現しなかった: 2 文字の語の誤字補正（「単語」で「英語」が混ざる）は今の docs では出ない
    （ほかの語は試していない）
- PR #53 の協議で見つかった、既存の Markdown を持ち込んだときに黙って壊れる所（導入派が
  仮のリポジトリで見つけ、司会が手元で再現した）: `input.dir = "docs"` で `docs/README.md` は
  `/README/` になり、`dist/index.html` が無いのでサイトの `/` が 404。`input.dir` の外を指す
  `../../README.md` は `resolve_relative`（`yuzu-core/src/urlpath.rs:98-113`）がルートより上の
  `..` を捨てるので `/README/`（= `docs/README.md`）に解決され、`check --no-fmt` は
  「問題ありません」と出る。原稿 0 件の警告はルート直下の `.md` しか数えない

### 87 Windows・macOS のテスト ✅

**概要**: 配布している 4 ターゲットのうち、テストしているのは Linux だけ。ci.yml に
Windows と macOS の `cargo test` を足し、落ちたテストを直す。

- 現状: ci.yml の check ジョブは ubuntu-latest だけ。release.yml は 4 ターゲットでビルドして
  `--version` を確かめるだけ。Windows でのパスの区切り（`\`）・大文字小文字・シンボリック
  リンク・権限（600）の扱いは**未確認**。テストには `/tmp`・Unix の権限・symlink を前提に
  したものがある（`#[cfg(unix)]` で外しているものと、外していないものが混ざっている見込み）
- やること: windows-latest・macos-latest で `cargo test --workspace`（静的検査・docs・e2e は
  ubuntu のジョブのまま）。落ちたテストを「コードの不具合」と「テストの前提」に分けて直す。
  コードの不具合が出たら、v0.20 の範囲で直すか切り出すかをその場で決める。テストの前提で
  外したテストはこの節に記録し、Windows で動作が違うもの（権限・symlink 等）はリリースノートに書く
- 判断点: 実行の頻度（協議の推奨は PR ごと = 先頭に置く理由と揃う。公開リポジトリの標準
  ランナーは無料の見込みだが**未確認**なので、着手時にユーザが料金を確かめ、問題があれば
  main だけへ下げる）/ Windows で通らないテストを `cfg` で外すか直すか / CLI の e2e を
  Windows でも実行するか
- 工数: 中（Windows で何件落ちるかが分からない）
- 決定（10-15。ユーザが推奨案で決めた）と実装
  - **実行の頻度** — PR ごと（料金は確かめないまま推奨どおりに始めた）。ci.yml の `test-cross`
    ジョブ（windows-2025・macos-15 = release.yml の build と同じランナー）で
    `cargo test --locked --workspace --no-fail-fast`。所要は Windows 約 5 分 40 秒・macOS 約
    2 分 50 秒（check ジョブは約 4 分 30 秒）。`--no-fail-fast` は、最初の実行で yuzu-cli の失敗で
    止まり、後の crate の結果が出なかったため
  - **改行コード** — `.gitattributes` で LF にそろえ、Windows でもテストの入力とスナップショットを
    同じバイトで取り出す。CRLF の解釈を試す kabosu の toml-test と、上流のライセンス文を写した
    もの（CRLF が混ざる）は `-text` でバイトのまま残した（既存のファイルは renormalize で変わらない）
  - **CRLF の原稿** — Windows の git は既定（`core.autocrlf=true`）で原稿を CRLF で取り出すので、
    `yuzu fmt --check` と `yuzu check` がすべての原稿を整形差分（error）にしていた（build はできる）。
    改行コードだけの違いは差分にせず、`yuzu fmt` は原稿の改行コードで書き戻す（`LineEnding`・
    `same_ignoring_line_endings`。CRLF と LF が混ざった原稿も差分にしない）。原稿の改行コードへ
    戻すのは frontmatter の後ろだけで、frontmatter は改行コードも原稿のバイトのまま残す（PR #54 の
    レビュー指摘。全文を戻していたため、LF と CRLF が混ざった属性行がそろっていた）
  - **通らないテスト** — 「コードの不具合」と「テストの前提」に分け、不具合は直し、前提は外して
    ここに記録する。CLI の e2e を Windows で実行するのは v0.21 へ移せる候補のまま（行っていない）
- 結果: macOS は最初の実行ですべて通った。Windows は 2 回の修正で通った
  - **Windows で動作が違った不具合（直した。リリースノートに書く）**: 人向けの診断のパスが
    `content\guide/x.md` のように `\` と `/` の混ざった表記になっていた（json・github 形式と同じ
    `/` 区切りにした）/ 合成ページの route の設定値に `\` を書くと、Windows では区切りになって
    別のページ（`a/b`）になり、ほかの OS では使えない文字のエラーになっていた（入口の検証で
    すべての OS の設定エラーにした）/ 上の CRLF の原稿
  - **テストの前提で外したもの**: `\` を含むファイル名の入力 1 件（Windows では `\` がパスの
    区切りでファイル名にできない。`routes.rs` のテスト）。外部リンクのテストは rel を `/` 区切りで
    比べるよう直した（外してはいない）。もとから Unix だけのテストは 20 件（シンボリックリンクと
    権限 600 を作るもの。Windows ではリンクの作成に権限が要る）で、preview のテストのモジュール
    もこれに合わせて Unix だけにした
  - **確かめていないこと**: Windows の実機での CLI の動作（e2e）。ログの `page=` は Windows では
    `\` 区切りで出る見込み（**実機未確認**。人向けの診断と違い、表記はそろえていない）

### 88 frontmatter の読み込み ✅

**概要**: frontmatter（と openapi / jsonschema の YAML）を読むパーサを、メンテナンスの
終わった unsafe-libyaml を使わないものへ置き換える。あわせて、frontmatter の型エラーを
日本語・ファイル上の行・全件で出す（10-04 見直しの持ち越し）。

- 現状
  - serde_yaml_ng 0.10.0（最新）を 3 か所で使う: frontmatter の読み込み
    （`yuzu-core/src/frontmatter.rs`）・`frontmatter-unknown-key` の lint（`lint.rs:555`）・
    openapi / jsonschema（`yuzu-render/src/apispec/render.rs`。`serde_json::Value` へ読む）
  - 依存の unsafe-libyaml に RUSTSEC-2024-0449（unmaintained）。`deny.toml` で理由付きで除外中
  - `order: "最初"` で `invalid type: string "最初", expected i64 at line 2 column 8`。英語・
    1 件ずつ・行は frontmatter の中での行（yuzu.toml のエラーは位置付き・日本語・全件）
  - 候補（10-14 時点）: serde-saphyr 2.0.0（serde でそのまま読める。MSRV 1.89 で、ワークスペースの
    1.87 を上げることになる）/ saphyr 0.2.1（MSRV 1.85。値の木を読むだけで型の検査は自前 =
    kabosu の decode と同じ考え方で全件・位置付きにしやすい）。どちらも MIT OR Apache-2.0
- やること: パーサを置き換え、3 か所を同じ読み込み口に通す。frontmatter はキーごとに型を
  検査して全件を日本語で出し、行はファイル上の行に足し直す。`deny.toml` の除外を外す。
  YAML 1.1 由来の書き方（`yes` / `no`・`on` / `off` の真偽値など）の解釈の差を確かめ、
  変わる書き方は docs に書く。読み方が変わるなら `CACHE_FORMAT_VERSION` を上げる
- 判断点: どのパーサにするか / MSRV を上げるか（README・release.yml・docs と ci.yml の
  msrv ジョブ（`ci.yml:876-882`）も直す）/
  解釈が変わる書き方を設定エラーにするか、警告にするか、黙って新しい解釈にするか
- 確かめること: docs・雛形・テストの原稿の frontmatter が置き換えの前後で同じ値に読めること。
  apispec のスナップショットが変わらないこと
- 工数: 中
- 決定（10-17 に着手時に確認したが応答が無く、推奨案で仮決めした。10-18 にユーザが推奨案のまま確定）と実装
  - **パーサ** — saphyr 0.2.2。serde-saphyr 2.0.0 は serde 経由なので最初の 1 件で
    止まり（全件にできない）、`draft: y` / `yes` / `on` を黙って true、`1_000` を整数として読む
    （10-17 に手元で確かめた）。saphyr は位置付きの値の木を読むだけで、型の検査は自前
    （yuzu-core の `yaml.rs` と `frontmatter.rs`）。frontmatter・未知キーの lint・openapi /
    jsonschema の 3 か所を `yaml.rs` の同じ読み込み口に通した
  - **MSRV** — 上げない（saphyr は 1.85。ロックされた依存はワークスペースの 1.87 で選ばれる）
  - **YAML 1.1 の書き方** — エラーにする。真偽値のキーの `yes` / `no`・`on` / `off`・
    `y` / `n` と、整数のキーの先頭 0（`010`）・`_` 区切り（`1_000`）は、置き換え前もエラーだった。
    文言を日本語にして書き直しを案内する（`true` か `false` で書く・先頭の 0 を外す）
  - **最後のキーのブロックスカラー（`|` / `>`）の末尾の改行** — YAML の仕様どおり残す。
    以前は切り出しで落としていたので、最後のキーのときだけ改行が無かった。docs に `|-` / `>-` を書いた
  - **全件の範囲** — 全ページ分を集めて出す。yuzu.toml と同じ「（N 件）:」＋
    `パス:行:列: 文言` の形で、行・列はファイル上の位置（列はバイト基準）。終了コードは従来どおり 2
  - **スカラーの解釈** — 置き換え前（serde_yaml_ng）と同じ境界にした（先頭 0 の 10 進数・`_` 区切りは
    文字列、`0b`・符号付きの 16 進 / 8 進は整数、u64 まで、`.inf` / `.nan` は JSON では null）。
    文字列のキーはスカラーの原文のまま（`title: 0x10` は「0x10」）
  - **別名の展開の上限** — saphyr は別名（`*x`）の展開を数えないので、入れ子の別名で指数的に
    膨らむ（10 個ずつ 7 段で 3.4 秒）。展開するノードを合計 20 万までに制限した（serde_yaml_ng にも
    同じ種類の上限があった）
  - `deny.toml` から RUSTSEC-2024-0449 の除外を外した。saphyr・saphyr-parser は crate の LICENSE が
    本文を持たない（上流の `.licenses/` を参照する）ので、公開コミットの原文を
    `licenses/supplements/` に置いた。`CACHE_FORMAT_VERSION` を 24 → 25 に上げた
- 結果
  - **同じ値に読めることの確認**: docs・雛形・テストの frontmatter 28 件と、openapi / jsonschema の
    ブロック・ファイルと kabosu の toml-test の JSON（計 212 件）を、置き換えの前後で読み比べた
    （一時的な比較用のテストで行い、コミットしていない）。食い違いは toml-test の JSON 3 件だけで、
    `"\u0000"` のようなエスケープした制御文字を以前は読めず、今は読める。apispec のスナップショットは
    変わらない
  - **置き換えで変わる書き方**（どれも黙って値が変わるものではない。最後の 1 つは上の決定のとおり）:
    `title:<タブ>x` は構文エラーになる（以前は通った。saphyr が `:` の後のタブを受け付けない）/
    配列の要素の値なし（`aliases: [a, ~]`）は型のエラーになる（以前は「~」という文字列だった）/
    全体を字下げした frontmatter は読める（以前は構文エラー）/ 最後のキーのブロックスカラーに
    末尾の改行が付く
  - **PR #55 のレビュー指摘（2 件。再現して直した）**: (1) saphyr はスカラーを原文のまま受け取る
    設定だとキーを引用符のスタイルとタグ込みで比べるので、`draft: true` と `"draft": false` が別の
    キーとして通り、後の false が勝って下書きのページが公開されていた。同名のキー（スカラーの原文が
    同じもの）を重複のエラーにした（frontmatter・未知キーの lint・API 仕様の 3 か所とも）/
    (2) 引用符を先に見て、明示のコアタグ付きの値（`!!bool "true"`・`!!int "42"`）を文字列にしていた
    （OpenAPI の `nullable: !!bool "true"` の「null 許容」が消えた）。タグを引用符より先に見て、
    タグに合わない値（`!!int "x"`・`!!bool yes`）はエラーにした（どちらも serde_yaml_ng と同じ）
  - **確かめていないこと**: YAML 1.2 の仕様の網羅（yaml-test-suite）。saphyr 側の試験に任せる
- 別件（Phase 88 の外）: 10-17 に ruzstd 0.8.2（mikan が分かち書きモデルの伸長に使う）へ
  RUSTSEC-2026-0344（小さな入力でメモリを使い果たす）が出て、deps.yml の advisories が失敗した。
  ユーザの判断で別の PR（#56。10-18 にマージ）にし、0.9.1 へ上げて検索 wasm と通知を
  作り直した。crates.io の mikan 0.2.1 は ruzstd 0.8 のままだったので、ruzstd の要件だけを上げた
  mikan 0.2.2 を公開した（#58。10-18。ソースは 0.2.1 と同一）
- 別件（Phase の外）: 10-18 にユーザの判断で MSRV を当時の最新の stable 1.99 へ上げた（ワークスペース
  1.87・kabosu と tankan 1.85 から。3 つとも同じ版）。cargo の依存の選び方はワークスペースでいちばん
  低い MSRV に合わせるので、1.85 のままだと globset 0.4.20・sha2 0.11.1（1.88）・comrak 0.56（1.89）・
  ordered-float 5.5（1.90）が上がらなかった。clippy の指摘 53 件（let チェーンへのまとめ直し 48 件・
  `is_multiple_of` 4 件・`as_chunks` 1 件）を直した。依存の更新は別の PR。kabosu・tankan・mikan の
  crates.io の MSRV は次に公開するときに変わる。リリースノートに書く

### 89 検索の順位 ✅

**概要**: docs で「設定」と検索して設定のページが上位に出ない（10-07 見直しの D2）のを直す。
あわせて、検索の対象から外す frontmatter と、watch 中に辞書を差し替えたときのずれ（B5）を扱う。

- 現状
  - 同義語の変形（`mikan/src/engine.rs` の `expand_queries`）は語ごとに重み 1.0 で足すので、
    同義語の組をそのまま書いた節が 2 語分の点を得る。docs の
    `synonyms = [["図", "ダイアグラム"], ["設定", "コンフィグ"]]` の例を書いた節が「設定」の
    1 位（7.29）になり、2 位以下は 2.2 前後。「シーケンス図」「ER図」でも同じ節が 1 位になる
    （10-07 に確認）
  - ページタイトルとの一致を優遇しているかは**未確認**。ページや節を検索から外す手段は無い
  - B5（10-07 見直し。**実機未確認**）: watch 中に辞書ファイルの中身だけを変えると、索引と
    ブラウザのトークナイザがずれる。モデルのバイト列は build のたびに dist へコピーするが、
    Tokenizer はセッションの `OnceLock`（`yuzu-index/src/builder.rs:94`）に残って作り直されない。
    辞書の指紋を含む envKey を計算する `BuildSession::new` は、watch では `yuzu.toml` の文字列が
    変わったときしか呼ばれない。検索のキャッシュは全ページが当たると Tokenizer を呼ばないので、
    旧辞書で数えた節がそのまま残る。Tokenizer をモデルのハッシュで持ち直すだけでは、キャッシュに
    当たったページが残るので足りない（PR #29 のレビュー指摘）
- やること: 同義語のグループの中では最大の点だけを数える。タイトルとの一致を優遇する。
  frontmatter `search: false` でページを索引から外す。B5 は辞書の指紋を再ビルドのたびに比べ、
  違えばセッションを作り直す。2 文字の語の誤字補正はほかの語でも確かめ、再現すれば語の長さで切る
- 検索 wasm を作り直す（vendor-update スキル）。あわせて、作り直し忘れを CI で検出する。
  CI の検索の照合はネイティブの `yuzu search` を通り、`third-party-licenses.sh check` は crate と
  版の集合しか比べないので、版を上げない mikan の変更では wasm が古いままでも CI が通る
  （PR #53 の協議で整合派が指摘。92 の `Shard::parse` の修正も同じ）
  - wasm と `search.js`: `scripts/build-search-wasm.sh` が次の入力のハッシュを wasm の横に記録し、
    ci.yml が今の入力と照合する（記録を書くのはこのスクリプトだけ）。対象は mikan・mikan-wasm の
    `src/` と Cargo.toml / wasm32 向けの依存の木（`cargo tree -p mikan-wasm --target
    wasm32-unknown-unknown -e normal,features`。`third-party-licenses.sh:113-115` と同じく
    接頭辞と path 依存の行（絶対パスと workspace の版を含む）を除く。wasm-bindgen の版と
    features の違いもここに出る）/ ルート Cargo.toml の `[profile.release]` と
    `[profile.wasm-release]` / スクリプト自身
  - 入れないもの: Cargo.lock の全体とルート Cargo.toml の全体（wasm に関係しない依存の更新と
    リリースの版上げでも落ちる。08-01 以降、この 2 ファイルを変えたコミットは 31 件、mikan の
    `src/` を変えたコミットは 0 件）/ `mikan/assets`（分かち書きのモデルは `builtin-model` の
    ときだけ埋め込まれ、wasm では無効 = `mikan/src/lib.rs:53-56`）/ rustc と wasm-opt の版
    （stable で固定していないので記録だけにする）。テストだけの変更でも照合は落ちるが、mikan を
    変えることは少ないので受け入れる（記録だけを更新する手段は作らない = 作り直し忘れの抜け道になる）
  - 同梱の手書きの JS（`crates/mikan-wasm/js/*.js`。スクリプトがコピーするだけ
    = `build-search-wasm.sh:44`）は、コピー先とのバイト一致で照合する（PR #53 の再レビューの指摘）
  - wasm をバイト比較で照合しないのは、コミットした wasm にビルドした人の
    `~/.cargo/registry` の絶対パスが入っていて（10-14 に 45 か所を確認）、CI で作ると必ず違う
    バイトになるため。この絶対パスはすべての利用者のサイトの `_search/` に配られるので、
    作り直すときに `--remap-path-prefix` で取り除く
- 判断点: スコアの変更を wasm 側だけに置いて `FORMAT_VERSION` を据え置けるか / タイトルの
  優遇の重み / `search: false` はページ単位に限るか（協議の推奨は限る。frontmatter の形は
  後から戻せない）
- 確かめること: `yuzu search` とブラウザで同じ順位になること（wasm を作り直した後にユーザが
  ブラウザで確かめる）。docs ゲートで「設定」の上位 3 件（URL が `/reference/config/` で
  始まる結果）を照合する
- 工数: 小〜中（mikan の変更。native と wasm は同じ実装を通る）
- 着手時の確認（10-18）: 「設定」の 1 位は同義語の例を書いた節（7.33 = 「設定」1.91 ＋
  「コンフィグ」5.42）、設定のページの先頭の節は 14 位（1.893。本文が 470 で平均 137 の 3.4 倍あり、
  BM25 の長さの補正で下がる。タイトルの重み 2 では足りない）。「コンフィグ」は 1 節にしか無く
  idf が 4.79 と高いので、**ROADMAP の「同義語のグループの中では最大の点だけ」では max(1.91, 5.42)
  = 5.42 で 1 位のまま**だった。索引の側でタイトルの重みを上げる案は、W=10 で 2.281（次は 2.176）・
  W=20 で 2.457 と BM25 の飽和で差が広がらなかった
- 決定（10-18。ユーザが推奨案で決めた）と実装
  - **同義語** — グループをまとめて 1 語として数える（出現数はメンバーの合計、df はメンバーの最大 =
    Lucene の SynonymQuery。`mikan/src/engine.rs` の `SynonymSlot`）。上の理由で「最大の点だけ」から
    変えた。複数語のメンバーは語ごとの点の合計を 1 つの候補にし、グループの点は候補の最大。
    同義語のグループに入らない語（タイポ展開を含む）は従来どおり足し合わせる
  - **タイトルの優遇** — 検索時の倍率。節のタイトル（先頭の節はページタイトル、ほかは見出し）に
    クエリの語が入っていれば、一致した語の割合に比例して点を上げる（全語一致で 1.5 倍）。節ごとの
    タイトルの term_id を manifest の `docTitleTerms` に足した（mikan の `SectionInput` に
    `title_terms` を足したので、次に mikan を公開するときは 0.3.0）
  - **`FORMAT_VERSION`** — 据え置き（`docTitleTerms` は `serde(default)`。古い wasm は読まず、
    倍率が掛からないだけ。新しい wasm と古い manifest では空 = 倍率なし）
  - **`search: false`** — ページ単位だけ（Phase 88 の読み込み口に足し、`Page::in_search_index` で
    判定）。`CACHE_FORMAT_VERSION` 26 → 27（`CachedSection` の `title_terms` と合わせて 1 回）
  - **B5** — watch の再ビルドのたびに envKey（辞書ファイルの指紋を含む）を比べ、変わっていたら
    セッション（Tokenizer と検索のキャッシュ）を作り直す。zstd の skippable frame を足した辞書
    （伸長した中身は同じでバイト列だけが違う）で、作り直すこと・dist のモデルが新しい辞書になる
    ことをテストで確かめた（修正を外すとテストが落ちることも確かめた）
  - **検索 wasm の作り直し忘れ** — ROADMAP の仕様どおり `build-search-wasm.sh` が入力のハッシュを
    `wasm-inputs.sha256` に記録し、ci.yml の `search wasm inputs`（`--check`）が照合する。path 依存の
    行は絶対パスと版を外して名前と features だけ残した（mikan の公開の版上げは Cargo.toml の
    中身として検出される = wasm のバイトも通知も変わるので作り直しを求めるのは正しい）。
    `--remap-path-prefix` で wasm の絶対パスは 0 件になった（以前は 45 か所）
  - **2 文字の語の誤字補正** — 再現しなかったので変えない（語彙にある 8 語で、結果のすべてに元の
    語が入っていた。語彙に無い「見出」は「見出し」の節に当たり、妥当な補正だった）
- 結果（`yuzu search --root docs`）: 「設定」は設定のページが 1 位（2.824）。「コンフィグ」も
  同じ順位。「シーケンス図」「ER図」は該当の節が 1 位のまま、2 位にあった同義語の例の節が消えた。
  「デプロイ」は配信とデプロイのページが 1 位。docs ゲートで「設定」の上位 3 件を照合する
- ブラウザでの確認（ユーザ作業）: 10-18 にユーザが確かめた。`search_bg.wasm`（524,793 bytes）を読み込んだ
  状態で、「設定」「コンフィグ」の順位が `yuzu search` と同じ（設定のページが 1 位）
- PR #65 のレビュー指摘（3 件。どれも再現して直した）: (1) 複数語の同義語のメンバーに語彙に無い
  語があるとメンバーごと捨てていたのに、クエリの中の token はグループの語として外していたので、
  既知の語まで検索から消えていた（`[["browser", "web client"]]` で「web client」が web の doc に
  当たらない）。語彙にある token だけでメンバーの候補を作る / (2) 同じ語を含むグループが 2 つあると
  （lint.terms と search.synonyms の両方に書いた等）、その語の点を 2 回足していた。重なるグループを
  1 つにまとめる / (3) タイトル一致の判定を引用符の外の語だけで作っていたので、`"設定"` では設定の
  ページが 14 位だった。フレーズの構成語も判定に含める（完全一致の条件はフレーズ照合が別に見る）。
  検索 wasm を作り直した（527,448 bytes）。作り直す前の `build-search-wasm.sh --check` は作り直し
  忘れを検出して失敗した
- PR #65 の再レビューの指摘（1 件。再現して直した）: (2) の修正が構成 token が 1 つ共通なだけで
  グループをまとめていたので、`[["alpha", "client error"], ["beta", "server error"]]` が error だけで
  1 つになり、「alpha beta」でタイトルが alpha だけの doc にも全語一致の 1.5 倍が掛かっていた
  （一部一致なら 1.25 倍）。まとめる判定をメンバー全体（同じ表記のメンバー、または同じ term の
  1 語のメンバー）で行う。複数語のメンバーを term_id 列で比べないのは、語彙に無い token を除いた
  残り（どちらも error だけ）が同じになるため。検索 wasm を作り直した（527,031 bytes）

### 90 読者側の UI と見た目の設定 ✅

**概要**: favicon・フッター・ヘッダーのリンクを設定で足せるようにし（10-07 見直しの D8）、
読者側の UI の小さな穴（D10）と開発者向けの文言（D11）を直す。

- 現状
  - `base.jinja` に `<link rel="icon">` が無く、`public/favicon.ico` はサブパス配信では
    ブラウザが探すドメイン直下に出ない（docs サイトの `/yuzu/favicon.ico` は 404）
  - フッターはテンプレートに無く、ヘッダーはタイトル・検索・テーマ切替だけ。「社外秘」の
    表示や社内ポータルへのリンクにはテンプレートの上書きが要る
  - ヘッダーの検索欄は `font-size: 0.9rem`（`theme.css:269`。iOS Safari は 16px 未満の入力欄で
    画面を拡大する。iOS の挙動は**未確認**）・`aria-label` が無い。テーマ切替は押した状態を
    示さず、一度選ぶと「OS に従う」へ戻れない。ショートカットの表記が「Cmd+K」と
    「Cmd/Ctrl+K」で揃っていない
  - 検索の初期化に失敗すると「（コンソール参照）」（`search-ui.js:237`・`search-page.js:228`）。
    Admonition のラベルは英語（comrak の既定の Note / Tip 等）
- やること: favicon・フッターの文言・ヘッダーのリンクの設定キー。検索欄の 16px と
  `aria-label`、表記を「Ctrl/Cmd+K」に、失敗時の文言を読者向けに。テーマの追加は
  add-theme-asset スキルの手順で。ci.yml の docs のビルド（`ci.yml:130`）は `--base-url` を
  付けないので、サブパスで 404 になる今の不具合を検出できない。`--base-url` 付きのビルドで
  `rel="icon"` の href と実ファイルを照合する（リリース判定）。リリース判定は docs の dist を
  見るので、docs サイトへの favicon の設定もこの Phase で行う（93 から移した）
- 判断点: 設定キーの名前と型（`site.favicon`・フッター・ヘッダーのリンク。協議の推奨は
  この 3 つの最小限に絞る）/ Admonition のラベルを日本語にする設定を入れるか（i18n の候補
  `theme.strings` と重なる）/ テーマ切替をライト・ダーク・OS に従うの 3 状態にするか
- 確かめること: 手元の preview で favicon・フッター・キーボード操作・検索欄（ユーザ）。
  スナップショット。公開サイトの favicon はリリース後に確かめる
- 工数: 小〜中
- 決定（10-18 に着手時に確認したが応答が無く、推奨案で仮決めした。11-08 にユーザが推奨案のまま確定）と実装
  - **設定キー** — `site` に 3 つ: `site.favicon`（文字列。public/ のパスかフル URL）・
    `site.footer`（インラインの Markdown。`yuzu_core::render_inline_markdown` で描く）・
    `[[site.header_links]]`（`text` と `url` は必須。`javascript:` / `data:` / `vbscript:` は設定エラー）。
    リンクは `site.logo` と同じく base を前置し、外部 URL・`mailto:` はそのまま（`pipeline.rs` の
    `site_link_url`）。ヘッダーのリンクは狭い画面（≤50rem）ではナビの下に出す。フッターは印刷にも残す
  - **favicon の自動** — 自動で出す。`site.favicon` が無くても `public/favicon.ico` が
    あれば、base の下を指す `<link rel="icon">` を出す
  - **Admonition のラベル** — v0.21 へ移す（i18n の `theme.strings` でまとめて扱う）
  - **テーマ切替** — 3 状態にする。押すたびに OS の設定 → 今の見た目の反対 → もう一方 →
    OS の設定（最初の 1 回は必ず見た目が変わる）。今の状態と次の状態を aria-label と title に出し、
    アイコンを ◐ / ☀ / ☾ にする。OS の設定に戻すと localStorage の選択を消す
  - 検索欄を 16px（`1rem`）にし `aria-label="サイト内を検索"` を足した。ショートカットの表記を
    「Ctrl/Cmd+K」にそろえた（docs 3 か所・404 ページ）。検索の初期化に失敗したときの文言を
    「検索を読み込めませんでした。ページを再読み込みしてください」にした（原因はコンソールに出す）
  - docs サイトに favicon（ロゴの SVG）・フッター・ヘッダーのリンク（GitHub）を設定した。
    `docs/yuzu.toml` の `[site]` に 2 行足したので、インクルードの引用範囲を 25-45 → 27-47 にした
    （code-and-math の 3 か所・ci.yml・verify スキル・CLAUDE.md）
  - ci.yml の docs の手順の最後に、`--base-url /yuzu/` で作り直して `rel="icon"` の href が base の下を
    指し、そのファイルが dist にあることを照合する（リリース判定。修正前の docs では失敗することを
    手元で確かめた）
- ブラウザでの確認（ユーザ作業）: 10-18 にユーザが preview で確かめた。タブのアイコン・フッター
  （印刷プレビューにも残る）・ヘッダーのリンク（狭い画面ではナビの一番下）・検索欄・切替ボタンを
  4 回押して元に戻ること・`/` と Ctrl/Cmd+K
- PR #66 のレビュー指摘（1 件。再現して直した）: 外部 URL の判定（`urlpath::is_external_url`）が文字列の
  どこかに `://` があるかを見ていたので、`/search/?q=https://example.com/` のようにクエリに URL を含む
  サイト内リンクに base が付かなかった（ヘッダー・フッター・本文とも。`public_url` にも同じ判定があった）。
  リンク検査もこのリンクを外部として飛ばし、リンク切れを見逃していた。先頭の `scheme://` で判定する
  `has_url_scheme` を足し、`public_url` と `og:image` もこれを使う。本文 HTML が変わるので
  `CACHE_FORMAT_VERSION` 27 → 28。本文のリンクとリンク検査は Phase 90 より前からの不具合
- 確かめていないこと: iOS Safari の実機で検索欄が拡大しないこと

### 91 既存の原稿から始める人・他のツールから来た人へ ✅

**概要**: 既存の Markdown を持ち込んだ人が黙って壊れたサイトを出さないようにし、他の
ツールから来た人がつまずく違いを 1 ページにまとめる（10-07 見直しの D6）。PR #53 の協議で、
導入の手順で実際に止まる所（上の「現状の確認」の最後の項目）をこの Phase に加えた。
3 つの PR に分ける: (1) `input.dir` の外を指すリンクの扱い、(2) それ以外、(3) `search.page` /
`markdown.glossary.page` の `"/"` を設定エラーにする（v0.19.1 の入口検証の漏れ。小さいので先に出してよい）。

- 現状
  - 既存の Markdown を持ち込むと: `docs/README.md` がトップページにならず `/` が 404・警告も
    無い / ルートより上へ出る `..` のリンクが黙って別のページに解決される / 原稿 0 件の警告が
    ルート直下の `.md` しか数えない（`commands/build.rs:576-584`）/ `yuzu new .` の「空では
    ありません」（`commands/new.rs:59-61`）が「既存のフォルダで始める」の節を案内しない /
    持ち込んだ原稿は整形差分で check が失敗するのに、CI の例（`guide/quality.md:256`）に
    `--no-fmt` が無い（すべて 10-14 に確認）
  - 雛形 deploy.yml の中身が docs のどこにも無い（`guide/install.md`・`guide/deploy.md` は名前
    だけ）ので、既存のフォルダの人は別の場所で `yuzu new` してコピーするしかない。PR を検証する
    （公開しない）workflow の例も無い（`guide/quality.md:248-258` は check の 1 ステップだけ）
  - ナビは自動生成だけ（`nav.auto = false` は予約で効果なし）。ファイル名がそのまま URL に
    なる。frontmatter のキーは camelCase で yuzu.toml は snake_case。生 HTML・画像の大きさの
    指定が docs に無い
  - 雛形で、build のログは 5 ページ（用語集と検索結果ページを含む）・検索インデックスは
    4 ページ（検索結果ページを除く）・check は 3 ページ（原稿だけ）と出る。check は雛形の
    原稿の抑制の例を「抑制 3 件」と数える。何が公開物として出るかは `guide/internal.md` の表に
    しか無く、build のログは件数だけ
  - B8: 用語集ページは用語を `## {term}` で生のまま埋め込む（`markdown/glossary.rs:168`）ので、
    `__init__` は太字に、`Vec<T>` の `<T>` は生 HTML として消える（**実機未確認**）
- やること
  - PR (1): `resolve_relative` が `input.dir` の外へ出る `..` を捨てずに知らせる。リンク検査
    （`linkcheck.rs`）と描画（`urls.rs`）は同じ関数を通るので両側が揃う（93 の R5 とは独立）。
    描画される href が変わるなら `CACHE_FORMAT_VERSION` を上げる。既存のサイトで check が新たに
    失敗しうることをリリースノートに書く
  - PR (2): トップページが無いときの警告と、0 件の警告を `input.dir` の下も数えるように直す。
    `yuzu new` のエラーから手順の節へ案内する。build の最後に何を出したかの 1 行の要約
    （ページ・原稿の `.md`・llms.txt / llms-full.txt・検索・public の件数）を出し、ページ数の
    食い違いの答えにする。一覧は `SiteOutput::emitted` と `Page::emits_page_md` から作る（別の
    一覧を持つと v0.19.1 の R1 と同じずれが起きる）。用語の Markdown の記号をエスケープして
    から合成する（B8）
  - PR (2) の条件（PR #53 の再レビューと協議で決めた。導入派が 0.19.1 で 8 通りを試した）
    - トップページの警告は `index.md` の有無ではなく「今回の出力の記録（書いたファイル。ページ・
      同伴アセット・`public/` のコピーを含む）に `index.html` が無い」で判定し、理由（`/` の
      ページが draft・`input.ignore` で外れている・`README.md` がある等）を添える。`public/index.html`
      や同伴の `content/index.html` だけでトップページを作るサイトは警告しない（同伴の
      `index.html` だけの構成で正しいトップページが出ることを PR #53 の 3 回目のレビューで確認。
      ページと `public/` だけで判定すると誤って警告する）。draft を含む check では判定がずれる
      ので、警告は build と dev で出す。判定の関数を単体テストで確かめ（導入派の 8 通りと同伴の
      `index.html`）、e2e は配線の確認に 1 件
    - 利用者のファイル（同伴アセット・`public/`）が yuzu の生成物（トップページ・原稿の `.md`・
      llms 等）を上書きしたら警告する。利用者のファイル同士（`public/` が同伴アセットを上書き）は
      仕様なので除く。今は `index.md` と `content/index.html` が両方あると、同伴の HTML が生成した
      トップページを黙って上書きする（10-14 に確認）。`public/` はルート直下に固定なので、Web
      アプリのリポジトリの直下に yuzu.toml を置くと、アプリの `public/index.html` も同じく
      トップページを上書きする（導入派が再現）。上書きは出力の記録への 2 回目の書き込みで分かる
    - 要約は「生成した Markdown」と「実際に配信されるファイル」を混同しない: 件数は出力の
      記録（今回書いたもの）から数え、`public/` の `.md` は原稿の `.md` に数えない。`--force` と
      増分ビルド（書き込みを省いたファイルも数える）で同じ件数になることを確かめる
  - PR (3): `synth_page_problem`（`urlpath.rs:144-147`）は trim した後に空なら「作らない」と
    みなすので、`search.page = "/"` は検索結果ページを作らずに build も check も成功する（10-14 に
    確認）。元の値が空でないのに trim した後に空になるなら設定エラーにする（エイリアスの `"/"` は
    すでに設定エラー = `aliases.rs:57`）。空文字は今までどおり「作らない」
  - PR (2) の docs: 「他のツールとの違い・よくある書き方」のページ（90 で足す設定キーも
    含める）。deploy.md に雛形 deploy.yml の全文と `--root` での書き換えを載せる。PR を検証する
    （公開しない）workflow の例を yml ファイルにして `file=` で取り込み、ci.yml の SHA の照合
    （`ci.yml:77-86`。今は雛形 deploy.yml だけを読む）の対象に足す。雛形は docs のルートの外に
    あって `file=` で取り込めないので、docs の下に写しを置いて CI で差分を照合する。CI の例に
    `--no-fmt` を書く
- 判断点: `input.dir` の外を指すリンクを既存の `broken-link`（error）にするか、新しいルールの
  warning（`lint.rules` で外せる）にするか（導入派は「行き先が別のページになっていた不具合で、
  利用者が 0 人の今がいちばん安く直せる。docs と雛形にはルートの外へ出るリンクが 0 件」、範囲派は「既存のサイトの check が新たに失敗する
  非互換なので外せる warning に」）/ `README.md` を index として扱うか（route の規則は後から
  戻せないので、協議の推奨は v0.20 では警告だけ）/ 雛形の原稿を機能のカタログのままにするか
  （10-04 見直しの「細かな分かりにくさ」）/ 「他のツールとの違い」のページと v0.21 の「他ツール
  との比較」の分担（91 は書き方の違い、v0.21 は比較と選び方）
- 工数: 中（10-14 の協議で「小」から直した）
- 決定（10-18。ユーザが推奨案で決めた）
  - **`input.dir` の外を指すリンク** — 新しいルールの warning（`lint.rules`・`lintDisable`・行コメントで
    外せる）。既存の原稿は `docs/` から `../src/` を指すことが多く、すぐには直せない人が外して CI を
    通せるようにする。warning も外さなければ check は終了コード 1（着手時の確認では「check が失敗
    しない」と誤って説明したので、訂正して確かめ直した）。href は別のページへ書き換えずに残す
  - **`README.md`** — v0.20 では警告だけ（トップページが無いときの警告に理由として添える）
  - **雛形の原稿** — 今のまま。作り直しは v0.21 へ
  - **「他のツールとの違い」のページ** — 91 は書き方の違い、v0.21 は比較と選び方
- PR (3): `synth_page_problem` が、元の値が空でないのに `/` を外すと空になる値（`"/"`・`" / "`）を
  設定エラーにする（「サイトのルート（`/`）には置けません」）。空文字は今までどおり「作らない」。
  設定リファレンスの 2 行に追記（PR #67。10-18 マージ）
- PR (1)（PR #68。10-18 マージ）: `resolve_relative` は `..` が content より上へ出ると `None`。リンク検査は
  新しいルール `link-outside-content`（warning）、描画は href を書いたまま残す。build の警告の 1 行にも
  件数を出す。`CACHE_FORMAT_VERSION` 28 → 29
  - レビュー指摘（2 件。どちらも再現して直した）: (1) Windows で新しいテストが落ちた（診断のパスを
    文字列で比べていた。`rel_to_slash` で比べる）/ (2) lint は check だけのルールを評価しないのに、
    評価しなかったルールとして渡していたのは `external-link-broken` だけで、`link-outside-content` の
    抑制を未使用と報告して終了コード 1 にした。`route-case-conflict` も Phase 85 から同じで、発火する
    抑制まで lint が未使用と報告していた。`rules::CHECK_ONLY`（docs の「yuzu check が追加するルール」の
    節とテストで一致）を lint が評価しなかったルールとして渡す
- PR (2) は、コードの PR（2a）と docs の PR（2b）に分ける（docs のページが警告と要約の行を説明するので、
  コードを先に出す）
- PR (2a)（PR #69。11-06 マージ）: build の最後の報告と、持ち込んだ原稿で黙って壊れる所
  - **出力の記録に出どころ** — `OutputTracker::write` は書く側が `OutputKind`（ページ・リダイレクト・
    原稿の `.md`・`Site(SiteOutput)`・同伴アセット・`public/`）を申告する。記録をパスの文字列で分類しない
  - **要約の 1 行**（INFO）— 「出力: ページ 5（原稿 3・用語集・検索結果ページ）・リダイレクト 1・原稿の .md 4・
    llms.txt・llms-full.txt・検索 4 ページ・public 1」。件数は出力の記録から数える（`--force` と増分ビルドで
    同じ行・同じマニフェストになることを確かめた）。build 5・検索 4・check 3 の食い違いの答えにする。
    利用者のファイルで上書きされたページがあれば、内訳に「N 件は利用者のファイルで上書き」と添える
  - **トップページの警告** — 出力の記録に `index.html` が無ければ、理由（`index.md` が無い・draft・
    `input.ignore`）と、`README.md` があれば `/README/` になることを添える。`public/index.html`・同伴の
    `index.html` だけのサイトは警告しない。build と dev だけ。導入派の 8 通りは記録に残っていなかったので、
    協議の要約から組み直して単体テストにした
  - **上書きの警告**（10-18 に確認したが応答が無く推奨案で進め、10-19 にユーザが推奨案で確定）—
    利用者のファイルが生成したページ（トップページを含む）・リダイレクト・原稿の `.md` を上書きしたら
    警告する。docs が案内している `public/404.html`・`public/llms.txt`・`public/sitemap.xml` 等の
    置き換えは警告せず、要約の行の末尾に
    「（利用者のファイルを優先: 404.html）」と出す（ROADMAP の「llms 等も警告」と docs の案内が
    食い違っていたため。意図して置き換えた人に毎回警告が出て、消す設定も無い）
  - **0 件の警告** — `input.dir` の下の `.md` も数え、draft と `input.ignore` の件数を添える
  - **`yuzu new`** — 空でないフォルダのエラーに、docs の「既存のフォルダで始める」を添える
  - **B8** — 用語集の用語とタイトル・検索結果ページのタイトルの Markdown の記号をエスケープしてから
    合成する（修正前は `Vec<T>` が「Vec」、`__init__` が「init」になることを確かめた）。記号の集合は
    comrak の正規形と同じ（`$` は数式の記法のまま）。用語の見出しのアンカーが変わる（`#init` → `#__init__`）
  - レビュー指摘（1 件。再現して直した）: 出力の記録を rel の文字列だけで照合していたので、大文字小文字を
    区別しない FS で `content/index.md` と `public/INDEX.html` を置くと、`dist/index.html` は利用者の内容に
    なるのに上書きの警告が出ず、要約も「ページ 5」のままだった（`--force` と増分ビルドの両方）。
    記録は 1 ファイル 1 件にし、大文字小文字を畳んだ文字列で候補を探してファイルの同一性で判定する
    （孤児掃除と同じ規則。区別する FS では別のファイルとして記録する）。キーは先に書いたパスのまま
    出どころを付け替え、警告には利用者のファイルの実際の名前（`public/INDEX.html`）を出す
  - 2 回目のレビュー指摘（2 件。再現して直した）: (1) トップページの警告の理由をファイルシステムから
    別に調べていたので、ページの読み込みの走査とずれた。シンボリックリンクの `index.md`（走査はリンクを
    辿らない）を draft と、draft や `input.ignore` で外れた `README.md` を `/README/` になると案内し、
    原稿の `.md` がすべてシンボリックリンクだと 0 件の警告が「.md がありません」になった。理由は、
    ページの読み込みと同じ走査で分けた `yuzu_core::markdown_census` とビルドしたページから作る
    （大文字の `Index.md` も README と同じく、なったページを案内する）/ (2) 同伴アセットが上書きした
    ページを `public/` がさらに上書きすると、警告が配信されない同伴アセットを挙げた。上書きした側を
    `public/` へ付け替える
- PR (2b): docs
  - 決めたこと（10-20。ユーザが推奨案で決めた）: ページに他のツールの名前は出さず、書き慣れた書き方
    （`::: tip`・`sidebar_position`・`README.md` がトップページ 等）と yuzu の規則で書く（名前を出した
    比較と選び方は v0.21）/ ページはガイドの「インストールと最初のサイト」の直後に置き、後ろの
    11 ページの `order` を 1 つずつ振り直す
  - **他のツールとの違い**（`guide/migrate.md`）— ナビと URL・frontmatter と設定ファイル・記法・リンク・
    生 HTML と画像の大きさ・サイトの見た目（90 で足した設定キー）・移したあとに確かめること。書く前に
    試験用のプロジェクトで確かめた: `::: tip`・見出しの `{#id}`・`{{ }}`・`:smile:`・`[[…]]` は警告なしで
    文字のまま出る / `.md` を付けない相対リンクは書き換えも検査もしない / `.md` を付けた絶対パスは
    broken-link / 生 HTML の URL は `base_url` も付かず検査もしない / `.mdx` は同伴ファイルとして
    そのまま公開される（`input.ignore` で外せる）/ タイトルは `title`・最初の h1・ファイル名の順
  - **ワークフローの全文** — deploy.md に雛形 deploy.yml の全文（`docs/snippets/deploy.yml` の写しを
    `file=` で取り込む）と、`__YUZU_VERSION__`・`--root`・`branches` の書き換えを載せる。install.md の
    「既存のフォルダで始める」から案内する
  - **PR 検証の例**（`docs/snippets/pr-check.yml`）— `yuzu check --format github` と `yuzu build`。
    quality.md に取り込み、CI の例に `--no-fmt` を足す
  - ci.yml の `scaffold actions pins` が、docs の写しと雛形のバイト一致・PR 検証の例の actions の SHA・
    yuzu のインストール手順（コメントを除く）が雛形と同じかを照合する（3 つとも、写しを壊すと
    exit 1 になることを確かめた）。docs ゲートに 3 行
  - ブラウザでの確認（ユーザ作業）: 10-20 にユーザが preview で確かめた。他のツールとの違いのページ・
    deploy の「ワークフローの全文」・quality の「CI に組み込む」・install の「既存のフォルダで始める」の
    手順 5 と案内・サイドバーの並び（インストールの次）

### 92 fuzz ✅

**概要**: fuzz を定期実行にし、対象を kabosu から mikan（検索の索引の読み込み）と tankan
（図の描画）へ広げる。mikan の `Shard::parse` の panic と巨大確保（10-07 見直しの E2）を直す。

- 現状: fuzz.yml は手動起動だけで、対象は kabosu の 3 つ（decode・parse・roundtrip）。
  実行は 09-06 の 2 回だけ。`mikan/src/shard.rs:96` の `(term_count as usize + 1) * 4` は
  wasm32 で桁あふれし、長さの検査を通った後に範囲外の添字で panic する。`:137`・`:157` の
  `Vec::with_capacity(doc_freq as usize)` は入力の値をそのまま使う（**実機未確認**）
  - tankan の入口は `render_svg` の 1 つ（`tankan/src/lib.rs:43`）で、種には corpus の `.mmd`
    約 100 件を使える。yuzu は tankan の panic を回収してクライアント描画に切り替える
    （`yuzu-render/src/highlight.rs:301`）が、無限ループとメモリ超過は回収できず build ごと止まる
    （v0.18 Phase 77 で見つかった 2 件は gantt の panic と state の循環によるメモリ超過）
  - fuzz.yml の rust-cache は `crates/kabosu/fuzz` に固定（`fuzz.yml:28`）。定期実行は
    リポジトリに 60 日間動きが無いと GitHub が止める
  - `shard.rs:96` の桁あふれは usize が 32 bit のときだけ起きるので、64 bit で動く cargo-fuzz
    では見つからない。`:137`・`:157` は postings の読み込みの中で、`parse` だけを呼ぶ対象では
    届かない。64 bit では今のコードでも `term_count = u32::MAX` はエラーで返るので、素直に書いた
    単体テストは直す前から通る（PR #53 の協議で整合派が指摘）
  - postings には位置情報がある。`postings_with_positions`（`shard.rs:153`）の `:163` の
    `with_capacity(pos_count)` と `:166` の加算は、この関数からしか通らない（PR #53 の再レビューの
    協議で範囲派が指摘）。fuzz.yml は実行時間（`-max_total_time`）しか指定しておらず、
    `-timeout` の既定は 1200 秒なので、300 秒の実行ではハングを報告しない
- やること
  - `Shard::parse` を `checked_*` と確保量の上限で直す（`:137`・`:157`・`:163`）。長さの計算を
    usize の幅に依らない関数（u64 か checked の u32）に切り出し、その関数を単体テストで確かめる。
    直したら検索 wasm を作り直す（89 で足す照合が作り直し忘れを検出する）
  - fuzz の対象に mikan（位置情報付きの postings まで読む）と tankan の `render_svg`（corpus を
    種にする）を足す。対象ごとに別のジョブにして（`fail-fast: false`）、tankan の panic で他の
    対象が止まらないようにする。キャッシュの対象を広げる
  - 制限の値は fuzz.yml の対象ごとの設定（matrix）の 1 か所に書く: 実行時間
    （`-max_total_time`）・ハングの判定（`-timeout`。既定の 1200 秒より短く）・メモリの上限
    （`-rss_limit_mb`。既定と同じ 2048 でもリリース判定の基準なので明記する）。ジョブに
    `timeout-minutes` を付ける。publish-crate スキルの手元での実行は fuzz.yml の値を参照する
  - fuzz.yml に定期実行を足し、リリース判定のとおり手動で 1 回実行して確かめる。見つかった
    ハング・メモリ超過は直す。tankan / mikan を直したらパッチ版を出す（publish-crate スキル）
- 判断点: 定期実行の頻度と 1 回の時間 / tankan で見つかった panic をどこまで直すか（ハングと
  メモリ超過は必ず直す。panic は yuzu が回収するので延期できる）/ panic を延期するときの
  実行の仕方。libFuzzer は最初のクラッシュで止まるので、直していない panic があると定期実行が
  毎回同じ入力で失敗し、ハングを探せない。協議の案は `-fork` と `-ignore_crashes=1` で最後まで
  実行し、`-ignore_timeouts=0`・`-ignore_ooms=0` を明記する（fork のときはハングとメモリ超過も
  既定で受け流す見込みのため）。この動作は**未確認**で、使えなければリリース判定のとおり tankan
  の対象を定期実行から外す
- 決めたこと（11-08。ユーザが推奨案で決めた）: 定期実行は週 1 回・1 対象 600 秒・
  `-timeout=10`・`-rss_limit_mb=2048`（リリース判定の「同じ秒数の手動実行」は 600 秒）/ tankan の
  panic は、図種のパーサの中で直せる小さいものはこの Phase で直し、大きいもの・件数が多いものは延期して
  件数をリリースノートに書く（ハングとメモリ超過は必ず直す）/ PR は 3 本: (1) mikan の `Shard::parse`、
  (2) fuzz の対象と fuzz.yml・手動実行、(3) 手動実行で見つかった tankan の修正。`-fork` と
  `-ignore_crashes` の動作は (2) の最初の手動実行で確かめる（開発コンテナに C++ コンパイラが無い。
  tankan に panic が出なければ確かめる必要が無く、出て受け流せなければリリース判定のとおり tankan を
  定期実行から外す）。合否はプロセスの終了コードではなく、artifact の `timeout-*`・`oom-*` の有無で決める
- PR (1): mikan の `Shard::parse` と postings の読み込み
  - blob の開始位置を `blob_start`（u64）で計算する。32 bit の usize での桁あふれを、usize の幅に依らない
    値の単体テストで確かめる（64 bit では修正前も parse がエラーを返すので、parse だけのテストでは差が出ない）
  - 申告された件数（`doc_freq`・`pos_count`）での確保を、残りのバイト数で読める件数までに抑える
    （`bounded_capacity`。1 posting は 3 バイト以上・1 位置は 1 バイト以上）。64 bit の Linux は overcommit で
    32 GB の確保も通るので、修正前との差は通常のテストでは出ない（wasm32 では容量の桁あふれで panic、
    fuzz では malloc の上限で止まる）。上限の計算は単体テストで確かめる
  - doc_id と出現位置の delta の合計の桁あふれを `FormatError::PostingOverflow` にする（修正前は debug で
    panic・release で値が巻き戻っていた。テストは修正を外すと panic で失敗する）。variant を足すのは
    破壊的だが、mikan の次の公開は 89 の `title_terms` で既に 0.3.0
  - 検索 wasm を作り直した（528,750 bytes。`search.js` は同一）。壊れていないシャードの読み方は変わらない
    ので、`FORMAT_VERSION` と `CACHE_FORMAT_VERSION` は上げない
  - PR #80 でマージ（11-08）
- PR (2): fuzz の対象と fuzz.yml
  - 対象: mikan の `shard`（parse の後、全 term の postings を位置情報付きまで読む）と tankan の
    `render_svg`。kabosu と同じく `crates/<crate>/fuzz/` の独立した workspace（`Cargo.lock`・corpus・
    artifacts は .gitignore。入れ子のパッケージなので crates.io の配布物には入らない）
  - 種: mikan はエンコーダが書いたシャード 5 つを `fuzz/seeds/shard/` に置く（magic とバージョンを
    通らないと postings まで届かない）。今のエンコーダの出力と同じかを mikan のテストが照合し、
    `MIKAN_UPDATE_SEEDS=1` で書き直す。tankan は `tests/corpus/<図種>/*.mmd` を fuzz.yml が平らにして置く
  - fuzz.yml: 週 1 回（月曜 03:00 JST）の定期実行と手動実行。対象ごとに別のジョブ（`fail-fast: false`）。
    制限の値（600 秒・`-timeout=10`・`-rss_limit_mb=2048`）は `env` の 1 か所（対象で値を変えないので
    matrix ではなく env にした）。`timeout-minutes: 60`。合否は artifact と終了コードで決める:
    `timeout-*`・`oom-*` と 0 以外の終了は失敗、`crash-*`・`leak-*` は tankan だけ、最後まで実行できたら
    （終了コード 0）件数を Summary と警告に出して受け流す（`-fork=1 -ignore_crashes=1 -ignore_timeouts=0
    -ignore_ooms=0`）。artifact があれば upload する
  - publish-crate スキルの手元での実行を fuzz.yml の値にそろえ、CLAUDE.md に fuzz の運用を書いた
  - レビュー指摘（1 件。再現して直した）: judge は tankan に `crash-*` があると終了コードを見ずに成功に
    していたので、panic の後に OOM killer 等で artifact を残さず止まった実行（終了コード 1・137）も成功に
    なった。終了コード 0 をすべての対象で必須にし、tankan の panic は最後まで実行できたときだけ受け流す
    （手動実行で、panic を受け流して最後まで実行したときの終了コードが 0 であることを確かめていた）。
    judge の `run:` を取り出して 11 通り（件数・終了コード・対象の組み合わせ）を手元で試し、修正前は
    3 通りが誤って成功になることを確かめた
  - 手動実行（600 秒。run 42442784937・11-08）: kabosu 3 つと mikan は panic・ハング・メモリ超過とも 0。
    tankan はハング・メモリ超過 0・panic 16（受け流した）。fork モードは panic を受け流して 619 秒まで実行し、
    最後の集計は `oom/timeout/crash: 0/0/16`、終了コードは 0（判断点の「未確認」を解消）
  - PR #81 でマージ（11-08）
- PR (3): 手動実行で見つかった tankan の panic
  - 16 件はすべて state 図の `state/parser.rs:315` の `expect("事前スキャンで登録済み")`。事前スキャンは
    `"state "`（空白 1 つ）で `state X {` を見つけ、本処理は `split_whitespace` で行頭の語を取っていたので、
    両者が食い違うと未登録の名前を引いた。fuzz の入力は行頭の垂直タブだったが、`state<タブ>A {`・
    `state "説明" as A <<fork>> {`・`state {` でも当たることを確かめた
  - 行頭の語の取り方を `kind::keyword_of`（必ず行の先頭部分を返す）にまとめ、各図種のパーサ
    （flowchart・class・sequence・gantt・ER・state）から使う。`split_whitespace` で取った語の長さで残りを
    切り出すと、行頭に複数バイトの空白（U+2028 等）が並ぶ行で文字の境界の途中を切って panic する
    （class・flowchart・gantt・state で再現。fuzz の 600 秒では見つかっていなかった）
  - state 図の `state` の後ろの分解を `parse_state_decl` にまとめ、事前スキャンと本処理が同じ規則で
    composite の名前を決める。名前の無い `state {` はエラーにし、`expect` はエラーを返す形にした
  - `state<タブ>A {` のように panic してクライアント描画に切り替わっていた図が SSR で描けるようになり
    本文 HTML が変わるので、`CACHE_FORMAT_VERSION` を 33 に上げる。tankan の修正はパッチ版（0.2.2）で
    公開する（ユーザの作業。publish-crate スキル）
  - 手動実行（600 秒。run 42452688578・11-08。ブランチ phase-92-tankan-state）: 5 対象とも panic・ハング・
    メモリ超過が 0 件（tankan は 616 秒まで実行して `oom/timeout/crash: 0/0/0`・終了コード 0）。**リリース判定の
    fuzz の条件を満たした**（tankan の panic の件数をリリースノートに書く必要も無い）
- 工数: 小〜中

### 93 dogfooding と整理 ✅

**概要**: v0.20 の機能を docs サイトで使い、10-12 レビューの小さい整理（R4・R5・R9）と
運用文書の古い記述の残りを片付ける。ROADMAP の完了済みの内訳を別の場所へ移す。

- 現状
  - R4: `pipeline.rs` の page / search と 404 の `context!` に同じ式のキーが 11〜16 個ある。
    minijinja は未定義の変数を空・偽として通すので、片方に足し忘れても 404 ページだけ機能が
    黙って消える。対処案はページによらない値を 1 つにまとめて `..` で合成する（利用者が上書き
    したテンプレートを壊さないよう変数名は変えない）
  - R5: `linkcheck.rs` の `check_one` と `urls.rs` の `rewrite` が同じ 6 分岐（空・`#`・外部・
    `/` 始まり・`.md`・拡張子）を同じ順に書き、一致はコメントで縛っている（ddfd6aa はこの
    順序のずれの修正）。対処案は urlpath に分類の enum を置き、両側を網羅 match にする
  - R9: `CACHE_FORMAT_VERSION` を上げるのはコメントとスキルの手順だけで、v13 は上げ忘れて
    後から計上した（fb56ef5）。対処案は本文のスナップショットのハッシュを版の隣の定数と照合する
    テストか、キャッシュする型のフィールド名の指紋をヘッダーに入れる
  - 運用文書の古い記述（10-04 見直し）の残り: 7 crate の Cargo.toml の「README ロードマップ
    参照」（ロードマップは ROADMAP.md に分かれた）・tankan / mikan / kabosu の Cargo.toml・
    `fuzz.yml`・`ci.yml` が CLAUDE.md の「リリース手順」を参照する（今はスキルへの案内だけで
    1 段遠回り）・`crates/mikan/assets/model/README.md:23` が git 管理外の「設計ノート」に
    言及する。10-04 の対処案どおり、参照先が実在するかを verify で照合する検査も足す
  - axum を既定の features のまま使っていて、使っていない json / form / query が入る
  - ROADMAP は 1,700 行あまりで、約 7 割が完了済みの内訳。候補に「誰の何を解決するか」が
    書かれていない（10-04 見直しの「ROADMAP.md の肥大化」）
- やること: docs サイトにフッターを設定する（favicon は 90 で設定する）。R4・R5・R9。運用文書の古い記述の残り。
  axum の features。完了済みの内訳を移し、ROADMAP は「現在」と候補と各版の 1 行の要約にする
- 判断点: 完了済みの内訳の置き場所（docs サイトの開発者向けのページとして公開するか、
  リポジトリ内の別ファイルにするか）
- 決めたこと（11-08 に確認したが応答が無く、推奨案で仮決めした。同日にユーザが推奨案のまま確定）:
  完了済みの内訳はリポジトリ内の別ファイル（`ROADMAP-history.md`。公開サイトには出さない）へ移す /
  PR は 3 本: (1) R4・R5・axum の features、(2) R9、(3) 運用文書の古い記述と参照先の照合・ROADMAP の
  整理。docs サイトのフッターは 90 で設定済み（`site.footer`）だった。あわせて、90 で仮決めのままだった
  判断点 4 つもユーザが推奨案のまま確定した（リリース判定の「仮決めのままの判断点が無い」）
- PR (1): R4・R5・axum の features（内部の整理。出力は変えない）
  - R4: ページと 404 の `context!` に同じ式で並べていた 12 個のキー（site・nav_collapse・base_url・
    asset_url・live_reload の 2 つ・highlight・dark・theme_mode・search の 2 つ・theme_css_vars）を
    `common_ctx` の 1 つにまとめ、両方で `..common_ctx` として合成する（minijinja の `context!` の `..`）。
    テンプレートから見える変数名は変えない
  - R5: リンクの URL の分類を `urlpath::classify_link`（enum `LinkTarget`: 空・フラグメント・外部・
    ルート絶対・相対の `.md`・拡張子付き・その他）に置き、`linkcheck::check_one` と yuzu-render の
    `UrlResolver::rewrite` が網羅 match で使う。分類はデコード前・相対参照のパスだけデコードする規則も
    この 1 か所にした
  - axum: 既定の features をやめ、`http1`・`tokio`・`ws` だけにする（json・form・query の extractor は
    使っていない）。Cargo.lock から form_urlencoded・ryu・serde_path_to_error・serde_urlencoded が外れた
  - 変更の前後で、docs（295 ファイル。404.html を含む）と雛形（91 ファイル）の出力、docs の
    `check --format json` の出力がバイト同一
  - PR #83 でマージ（11-08）
- PR (2): R9（`CACHE_FORMAT_VERSION` の上げ忘れをテストで止める）
  - yuzu-cli のテスト `キャッシュの中身が変わったら版を上げる`: 記法を一通り使う試験用のプロジェクト
    （タブ・行ハイライトと行番号・表と表番号の参照・脚注・定義リスト・約物に隣接した強調・用語集の
    `<abbr>`・リンクの書き換えと base_url・画像・別名・図の SSR と図番号・`state<タブ>A {`・未対応の
    図種のクライアント描画への切り替え・数式・折りたたみ・`file=` と Markdown 断片の取り込み・
    frontmatter の lintDisable / readingTime / pageMd / search）を実際にビルドし、保存された
    キャッシュの中身（meta・body・search・llms。キーの source_sha256 等は外す）の SHA-256 を、
    `CACHE_FORMAT_VERSION` の隣の `CACHE_FINGERPRINT`（版, 指紋）と照合する。失敗時に書き直す値を出す
  - ROADMAP の 2 案のうち「本文のスナップショットのハッシュ」を、キャッシュに保存された中身そのもので
    行う形にした。生成のロジック・依存の更新（スナップショットに差分が出ないものも含む）・キャッシュする
    型の変更（JSON にフィールド名が入るので、もう 1 案の「フィールド名の指紋」も兼ねる）をまとめて検出する
  - 原稿は文字列から一時ディレクトリに書き（チェックアウトの改行の違いを持ち込まない）、2 回ビルドして
    指紋が同じことも確かめる（実行ごとに変わる値が入ると指紋に使えない）。取り込み（`file=`）のある
    ページは本文 HTML をキャッシュしない（v15）ので、取り込みは別のページにした
  - 本文 HTML を変えて版を上げない・版だけ上げる、のどちらでもテストが失敗することを確かめた。
    試験用のプロジェクトの原稿を書き換えたときも指紋が変わり版を上げることになる（利用者側でフル
    ビルドが 1 回走るだけ）。版は上げない（今の 33 の指紋として記録した）
  - add-markdown-feature・tankan-add-diagram・dependency-update スキルと CLAUDE.md の手順に、
    `CACHE_FINGERPRINT` の書き直しとこのテストを足した
  - PR #84 でマージ（11-10）。指紋のテストは Linux・Windows・macOS で同じ値で通った
- PR (3): 運用文書の古い記述・参照先の照合・ROADMAP の整理
  - 古い記述: 7 crate の Cargo.toml の「README ロードマップ参照」→ ROADMAP「v0.21 以降の候補」/
    tankan・mikan・kabosu の Cargo.toml と ci.yml の「CLAUDE.md「リリース手順」」→ `publish-crate`
    スキル（1 段遠回りだった）/ mikan のモデルの README の「設計ノートの方針どおり」→ 理由を直接書いた
  - 参照先の照合 `scripts/check-doc-refs.sh`（ci.yml の check ジョブ・verify スキル）: 運用文書と
    コードのコメント（Cargo.toml・workflow・スクリプト・CLAUDE.md・README・スキル・各 README・Rust の
    ソース。git 管理下の 216 ファイル）が指す、リポジトリのパス・`<名前>` スキル・ROADMAP「…」/
    CLAUDE.md「…」の節が実在するかを見る。ROADMAP.md・ROADMAP-history.md（過去の記録）と、利用者の
    プロジェクトのパス（`yuzu new` が作る `.github/workflows/deploy.yml`）は見ない。わざと壊した
    パス・スキル・節の 3 つを検出することを確かめた
  - ROADMAP の整理: 2,369 行を、ROADMAP.md（「現在」・候補・これまでの版の 1 行）905 行と
    `ROADMAP-history.md`（各版の要約と内訳 v0.1〜v0.19・v0.10.1 / 10-04 / 10-07 / 10-12 のレビューの
    記録）1,552 行に分けた。レビューの記録のうち未着手の 5 項目（10-12 の R6・R7・R8・R10 と、v0.10.1 の
    開発コンテナのインストーラ）は、候補の「レビューからの持ち越し（未着手）」に写した。分ける前の
    742 行目以降の行がすべて新しい 2 ファイルのどちらかにあること・「現在」の節が変わらないことを
    スクリプトで確かめた
  - release スキル: マイナー版のときは「現在」の節を ROADMAP-history.md の「各版の内訳」へ移し、
    ROADMAP.md に 1 行を足す手順にした。タグの本文の素材も ROADMAP-history.md から取る。README の表・
    tabs.rs のコメント（Phase 50 の理由）の参照先も ROADMAP-history.md にした
  - CI で見つかったもの: stable が Rust 1.100.0 に上がって clippy の `needless_bool` が glossary.rs に出た
    （main でも落ちる）/ mikan の Cargo.toml のコメントを直したので検索 wasm の入力のハッシュが変わった
    （作り直した wasm はバイト同一）
  - レビュー指摘（2 件。どちらも再現して直した）: (1) `check-doc-refs.sh` が `mapfile`（Bash 4 以降）を
    使い、macOS 標準の Bash 3.2 では終了コード 127 で止まる → `while read` で配列に積む。あわせて、実在する
    UTF-8 のロケールを選ぶ（macOS に C.UTF-8 が無いと日本語の節の名前の照合がバイト単位になり黙って抜ける）
    / (2) 未着手の項目を、移した 5 つのほかに 19（10-04 の 9・10-07 の E1・E3〜E6・F2・F3・F5・F6・F8）
    履歴にしか残していなかった（`⬜` と `- **` の形の行しか探していなかった）→ 候補の「レビューからの
    持ち越し（未着手）」に見出しを写し、未着手の状態はそこで管理すると書いた。履歴の ⬜ の見出しが
    ROADMAP.md にもあるかを `check-doc-refs.sh` が照合する（24 項目。1 つ消すと検出することを確かめた）
  - 再レビューの指摘（1 件）: Bash 3.2 は `$heading」` の `」` のバイトを変数名に含めて unbound にし、
    診断が欠けた名前を出せずに止まる → `${heading}`・`${text}` と囲んだ
  - PR #85 でマージ（11-14）
- その後: ほかのスクリプト（vendor-advisories.sh・third-party-licenses.sh・vendor-mermaid.sh・
  build-search-wasm.sh）にも、日本語が続く変数の展開が 8 か所あった（PR #85 より前からある。
  vendor-advisories.sh は成功時の行なので、macOS では勧告が 0 件でも止まる）→ `${…}` と囲み、ci.yml に
  「scripts の Bash 3.2 互換」（変数の直後の ASCII 以外の文字と、mapfile・readarray・連想配列を grep で
  探す。コメントの行は見ない）を足した。build-search-wasm.sh を直したので検索 wasm の入力のハッシュを
  更新した（wasm と search.js はバイト同一）
- 工数: 小〜中

</details>

<details>
<summary>完了済み: v0.19（Phase 81〜86）の内訳</summary>

テーマは「**配布物と第一印象**」。10-04 の見直しで 3 人が合意した優先順位の先頭
「配布物として必要なもの」に、10-07 の見直しで見つかった「公開してはいけないものが外へ
出る」3 件と、初めて使う人が最初に踏む食い違いを加えて 6 つの Phase で消化した。先に
v0.18.1（同梱 mermaid・KaTeX の勧告対応と不具合 4 件）を出している。判断点は各 Phase の
着手時に決めた（Phase 84 は質問に応答が無く、推奨案を計画に書いて計画の承認で確定。
Phase 85 の 1 つは 2 回尋ねて応答が無く、実装の後に改めて尋ねて確定した）。
`CACHE_FORMAT_VERSION` は Phase 83 で frontmatter に `pageMd` を足したので 23 → 24 の 1 回。
ブラウザ・macOS・GitHub の実リポジトリが要る確認はユーザが行った。

- **81 第三者のライセンス表記** — アーカイブ用は cargo-about（0.9.2）で release.yml の
  `licenses` ジョブがリリースのたびに作る（コミットしない）。dist 用は資産の隣にテキスト 2 枚
  （`_assets/vendor/`・`_search/` の `THIRD-PARTY-LICENSES.txt`）で、バイナリに埋め込むので
  生成してコミットする。mermaid は npm の tarball に切り替え、同梱の source map から束ねた
  60 パッケージの LICENSE を集める。vendor の README は配信から外し、3 crate に LICENSE。
  レビュー指摘で、cargo-about が本文の無い crate で SPDX の雛形に戻る（`--fail` でも止まらない）
  ことへの補い（`about.toml` の clarify・`licenses/supplements`）を入れた
- **82 脆弱性の窓口と依存の監視** — SECURITY.md（受領 7 日・修正 90 日が目安）。dependabot は
  月次で、本文 HTML が変わりうる組とそれ以外に分ける。cargo-deny は licenses・bans・sources を
  PR ごと、advisories を deps.yml（週次）に分けた。初回の勧告は syntect の `default-fancy` を
  やめて 10 crate を依存から外して解消し、bincode だけ理由付きで除外。vendor 資産の勧告も
  定期照合し、mermaid 11 系で直せない 5 件は「GHSA とパッケージ@版」の組で除外（mermaid 12 で
  見直す）。検索 wasm に入る crate の版の照合もここで足した
- **83 公開範囲の制御** — 原稿の `.md` の配信をサイト全体（`llms.page_md`）とページ単位
  （`pageMd`）で止められる（止めたページはコピーボタンも出さず、llms.txt は HTML を指す）。
  dev / preview は localhost・IP 以外のホスト名を `dev.allowed_hosts` に無ければ 403
  （DNS リバインディング対策。WebSocket は Origin も）。docs「社内で公開する」。レビュー指摘で、
  止めた生成物を出力マニフェストの有無に関係なく消すようにした
- **84 docs と雛形を実際の動作に合わせる** — 設定例を TOML に揃え（否定 grep で CI が縛る）、
  既定値・監視範囲・README の説明を直した。雛形に `content/guide/index.md`、用語集は同じ階層の
  末尾（レビュー指摘で index として置いた用語集も）。雛形 deploy.yml はリリースのアーカイブを
  SHA256SUMS で照合して使う。`-h`・`-V`・`help` を日本語に、`base_url` の `.` 始まりは設定エラー。
  docs に「インストールと最初のサイト」「見た目の調整」「よくある質問とトラブル」と図の選び方。
  docs サイトはリリースのタグで公開する
- **85 build が壊れたページを黙って出さない** — check と同じ関数を build のページ集合で回し、
  リンク切れ・取り込みの失敗を最後に 1 行で知らせる（終了コードは 0 のまま。2 回目以降の
  build でも出る）。原稿 0 件の警告・Mermaid の警告にページ名・ログの時刻は dev / watch だけ・
  色は端末のときだけ。大文字小文字を区別しない FS では、旧出力が今回と同じファイルなら消さずに
  大文字小文字を付け直す（same-file で判定。macOS の実機で確認）。`route-case-conflict`・
  check の画像の判定を build のコピー対象に・`check --no-fmt`・原稿の書き込みを一時ファイル経由に。
  レビュー指摘で、一時ファイルを固定名にしない・作成時から 600 にする。client 描画の Mermaid の
  構文チェックは v0.20 へ回した
- **86 dogfooding** — 多くは 81〜85 で前倒しで済んでいた。利用者のサイトに出るライセンス表記を
  docs に書き、docs サイト自身でも照合。ブラウザでの確認で、dev / preview がテキストファイルを
  文字コード無しで返して日本語が化けるのを見つけ、`text/plain`・`text/markdown` に
  `charset=utf-8` を付けた（レビュー指摘で HTML には付けない。nginx の例も同じ）。雛形
  deploy.yml を実際の GitHub リポジトリで動かし、macOS で孤児掃除を確かめた

リリース後の **v0.19.1**（10-12）で、10-12 レビュー（Rust の実装をメンテナンスのしやすさの
観点で見直したもの）で 3 者が一致した最優先 3 件を直した。どれも同じ判断が 2〜3 か所に別々に
書かれていて手で揃えていたところから出ていた不具合で、手元で再現してから直した（PR #52）。
`CACHE_FORMAT_VERSION`・検索の `FORMAT_VERSION`・本文 HTML は変えていない。

- **R1 dist に何を出すか** — 書き出し（pipeline の syntect.css・sitemap・build_id）・その補集合の
  `unpublished_outputs`・リンクの有効ターゲットの `GENERATED`（linkcheck）が別々の一覧を持ち、
  `output.clean = false` で `--force` した後に syntect.css と build_id が残る・check が必ず出す
  `/404.html` を broken-link にする（build の件数にも入る）・llms を止めても `/llms-full.txt` への
  リンクが通る、と食い違っていた。yuzu-core の `SiteOutput`（404.html・llms.txt・llms-full.txt・
  sitemap.xml・syntect.css・build_id・`_assets`・`_search`）がパス・ディレクトリか・今回出すかを
  網羅 match で決め、書き出し・掃除・check・検索インデックスを作るかがすべてこれを通る。
  レビューの対処案は「`ALL` への登録漏れをテストで確認」だったが、テストでは一覧に無い variant を
  作れず検出できないので、enum と `ALL` を 1 つのマクロから作った。PR のレビュー指摘で、止めた
  syntect.css でも常に出す `_assets/` の中のパスはリンク先として通す（`theme/static/` が同じパスに
  書き出せる）
- **R2 build と check の診断** — check は 11 系統を並べ、build は 3 系統を別に数えたうえで
  `route-case-conflict` を `lint.rules` だけで判定していたため、`lintDisable` が build では
  効かなかった（Phase 85 の不具合）。cli の `commands/collect.rs` に検査の並びを 1 つ置き、check
  （全部）と build（大文字小文字の URL・リンク切れ・取り込みの失敗）が範囲を選んで通る。抑制は
  `Collected::suppress` の後でしか読めない。`Diagnostic` はルール定義（`Rule`）を持ち、深刻度は
  そこから決まる（ID と深刻度を対で手書きしていた箇所と、設定由来の診断の `Warning` 直書きが
  無くなった）。仕様の中身の検証は Phase 85 の判断のとおり build の件数に入れない（描画のたびに
  全仕様をパースし直すことになり、出力も変わる）
- **R3 設定値と引数の入口検証** — `search.page = "../search"` で検索結果ページが出ないのに
  build も check も成功し、`theme.toc.levels` の不正値は位置の無い警告で既定へ縮退していた。
  `yuzu dev --host localhost` は指定していない `dev.host` を指す文言で落ち、`--watch` なしの
  `build --port` / `--host` は黙って無視されていた。cli の `read_config`（`load_project` と watch 中の
  読み直しが共有）が `yuzu_config::load_with` に core・render の規則（`synth_page_problem`・
  `toc_levels_problem`）を渡し、位置付きの設定エラーにする（yuzu-config に規則を写すと実装が
  2 つになるため）。`dev.host` と `--host` は `BindAddr`（IP アドレス）として読み込みの時点で
  検証し、`build` の `--port` / `--host` は `--watch` を必須にした。配信は `StartupSettings` から
  組み（dev / preview / build --watch が共有）、`pin_restart_only` はワイルドカード無しの
  分割代入で項目の追加に追随させる
- ci.yml の「e2e (build の報告とログ)」に 3 件の確認を足した

</details>

<details>
<summary>完了済み: v0.18（Phase 76〜80）の内訳</summary>

軸は「**公開サイトの仕上げ**」。公開物（HTML）の質は v0.12 以来手を入れておらず、
v0.13 Phase 61 からの持ち越し 4 件（`<head>` メタ / 見出しパーマリンクのキーボード到達性 /
ページメタ / OS ダーク追従）が候補欄に 4 版分残っていた。共有（SNS カード）・
検索エンジン（canonical）・支援技術（キーボード到達性）・OS 設定（ダーク追従）の 4 方向から
「公開サイトとして過不足ない」状態にした。Phase 76 の完了後、上級プログラマー・
上級マネージャー・一般利用者の 3 つの視点でプロジェクト全体を見直し、初めて使う人が
最初の数分で踏む不具合を Phase 77 として先に直した（残りの指摘は
「10-04 見直しの持ち越し」）。本文 HTML が変わる 2 件は Phase 78 に束ね、
`CACHE_FORMAT_VERSION` の bump は 22 → 23 の 1 回で済ませた。ブラウザが要る確認
（Tab 操作・ダーク表示・SNS カード）は、開発環境にブラウザが無いのでユーザが行った。

- **76 `<head>` メタ（canonical / OGP）** — `base.jinja` の `<head>` に canonical・
  `og:*`・`twitter:card`・`generator` を足し、新キー `site.image`（og:image の素材。
  `site.logo` は SVG で受け付けないクローラが多い）を追加。canonical / `og:url` /
  パス指定の og:image は `base_url` がフル URL のときだけ出す（sitemap と同じゲートを
  `UrlResolver::is_absolute_base` に揃えた。相対の canonical は同一性の宣言として弱い）。
  `og:type` は全ページ website、`twitter:card` は summary 固定、`og:locale` は `site.lang`
  が地域付きのときだけ（推測しない）、`generator` に版を含めない（バンプごとに
  スナップショットが動く）。レビュー指摘で `| url` を HTML 属性専用（`&` を `&amp;`）にし、
  `<script>` 内用の `| url_js` を新設した
- **77 初めて使う人が最初に踏む不具合の修正** — 6 件。
  (1) Linux の inotify は開いた・読んだだけのイベントも届け、種類を捨てる
  notify-debouncer-mini では `yuzu dev` の再ビルドが止まらなかった（10 秒に 33 回。macOS
  では起きない）→ notify を直接使い、監視スレッドで種類を絞って debounce する。
  監視スレッドの panic は `WatchFailure` で `serve` に知らせて配信ごと止め exit 2。
  (2) tankan の gantt が `5日` で panic・state の入れ子の循環でメモリを使い切った →
  パースエラーにし、描画側で panic を回収してクライアント描画へ（回収の仕組みは
  yuzu-core の `recover`。comrak の整形もこれに揃え、hook の差し替えをやめた。
  **hook の中では終了させない**）。
  (3) frontmatter の閉じ忘れが無言で、`yuzu fmt` が痕跡を消した → 新ルール
  `frontmatter-unrecognized`（error）で閉じ忘れ・TOML 形式・区切り線の誤読（comrak が
  切り出した中身が YAML のマッピングでない）を報告し、fmt はそのページを書き換えない。
  先頭の区切り線で始まる正常な文書は誤検出しない（レビュー指摘で、引用符付きキーや
  フロー形式の frontmatter を誤読と判定しないよう YAML として読む判定に直した）。
  (4) 雛形 deploy.yml が main を版指定なしでインストールしていた → `yuzu new` した版の
  `--locked --tag v<版>` に固定。
  (5) MSRV ジョブが `rust-toolchain.toml` に負けて stable で動いていた →
  `RUSTUP_TOOLCHAIN` で版を指定。1.85 では mikan の依存 ruzstd 0.8.2 が通らないので
  ワークスペースは 1.87、kabosu・tankan は 1.85。
  (6) `base_url = "/:x/"` で preview が panic・panic 時の終了コードが 101 →
  `without_v07_checks` と `{` `}` のエンコードで拒まずに配信し、panic は exit 2
- **78 本文 HTML の到達性とページメタ** — comrak の header_ids の既定出力（先頭の
  `aria-hidden` 付き空 `<a>`）は CSS の `visibility: hidden` と合わせてキーボードからも
  支援技術からも届かなかった。comrak の HeadingAdapter（yuzu-core の
  `markdown/heading.rs`）で id を見出し自身に付け、パーマリンクを末尾に `aria-label` 付きで
  出す（採番の入力は comrak と同じなので既存の `#id` は変わらない）。CSS は opacity と
  `:focus-visible`。読了時間と文字数は `markdown/reading.rs` が本文の文章を数え（日本語
  1 分 500 字・英数 200 語。コード・図・数式は数えない）、`theme.reading_time` と
  frontmatter `readingTime` で消せる。レビュー指摘で、数える場所を Markdown 断片の展開後
  （`render_body_html` の中）へ移し、本文キャッシュに載せた（原文で数えると ` ```include `
  で取り込んだ文章が抜けていた）
- **79 OS ダーク追従** — `data-theme="light"` を無条件で書いていたため、JS 無効や
  `theme.dark = false` では OS がダークでもライトだった。`data-theme` を付けない状態を
  「OS に従う」にし、ダーク定義を明示の選択（`html[data-theme="dark"]`）と OS 追従
  （`prefers-color-scheme` の `html:not([data-theme])`）の 2 系統にした（theme.css の
  手書きの 2 ブロックはテストで一致を縛り、syntect.css と `css_vars_dark` は `css.rs` の
  `dark_two_ways` が同じ生成関数から出す）。`theme.dark` は 3 値で、旧 `true` は toggle、
  `false` は light として読む（既存サイトの見た目は変わらない）
- **80 dogfooding** — 読了時間を本文の前（パンくずの下）へ移した。雛形 deploy.yml も
  docs.yml と同じく `https://<host><base_path>/` を渡し、利用者のサイトでも canonical・
  共有カード・sitemap.xml が出るようにした。雛形の原稿に新機能の実例を足し、docs サイトの
  og:image（`docs/public/images/og.png`。開発環境にフォントも画像ツールも無いので SVG を
  手で描いて resvg で書き出した）を設定。リダイレクト HTML の canonical は既に絶対 URL で
  変更不要と確認。ci.yml の `run:` に GitHub Actions の式を書くと bash より先に評価される
  罠を踏みかけ、CLAUDE.md に記録した。ユーザがブラウザで Tab 到達・読了時間・ダークの
  各経路・SNS カードを確認した（問題なし）

リリース後の **v0.18.1**（10-10）で、10-07 の見直しで 3 者が一致した 2 つを v0.19 より先に出した。

- **同梱資産の更新** — mermaid 11.16.0 → 11.17.2（08-06 公開の勧告 5 件。11.16.1 で修正）・
  KaTeX 0.17.0 → 0.18.11（GHSA-238p-pmpm-9mq7。0.18.2 で修正）。12.x / 0.19 は v0.20 以降で
  tankan の互換対象の版とあわせて決めるので、それぞれ 11 系・0.18 系の最新に留めた。
  npm の integrity と照合した tarball から取り、mermaid は CDN のファイルが tarball 内の
  ものと同一であることを確かめた。KaTeX 0.18.0 の CSS クラス接頭辞の変更は、テーマが参照する
  `.katex-display` に影響しない。mermaid 11.17.0 でクラス図の既定のレンダラが変わった
  （client 描画の見た目）
- **黙って誤った結果を出す不具合 4 件**（10-07 見直しの B1・B2・A4・B7）
  - サイト通し番号の本文キャッシュが、他ページの `order` の変更や図⇄表の差し替え（個数が
    同じ）で無効化されず古い図番号が残った。routesKey の組み立てを core の
    `SiteModel::routes_key` にまとめ（cli とテストが同じ関数を通る）、各ページの採番開始位置
    （`crossref_offset`）を入れた
  - `WatchIgnore` が絶対パスの全構成要素で隠しディレクトリを判定していたため、ルートの祖先
    （`~/.config/notes/`・`.claude/worktrees/…`）に `.` 始まりがあると dev / `build --watch` が
    黙って再ビルドしなかった。監視ルートからの相対パスで判定する。テスト専用の回避策
    `visible_tempdir` は削除
  - 通常の build でも `__yuzu/build_id`（ナノ秒の時刻）を書いていた。`build --watch` の
    ときだけ書く
  - 外部リンク検査の curl が `~/.curlrc` を読み、`--fail` があると 4xx が skipped に化けた。
    先頭に `-q`、`--proto` / `--proto-redir =http,https` を足した
  - 4 件とも、修正前の挙動で失敗するテストを足してから直した。ユーザが雛形でクラス図・
    状態遷移図・数式などをライト / ダークで確認した（問題なし）

</details>

<details>
<summary>完了済み: v0.17（Phase 72〜75）の内訳</summary>

軸は「**CLI の使い心地**」。v0.16 は kabosu の内部完成で利用者に見える変化がゼロだった。
CLI は v0.10 の `--format` 以来まとまった手入れがなく、オプションが増えるたびに 9 つの
`run()` を個別に触る構造のまま伸びていた。実行文脈（プロジェクトルート・出力形式・
静粛さ）を CLI の一段目で決めて各コマンドへ渡す形にし、`--root` と shell 補完を入れた。
記法・テーマ・レンダリング結果は変えていないので `CACHE_FORMAT_VERSION` の bump は無い。
Phase は基盤 → 一貫性 → 追加機能 → dogfooding の依存順で、各 Phase は着手時に判断点を
決めてから実装し、レビュー指摘（計 2 件）と CI で発覚した既存の不具合（1 件）を
同じ PR で取り込んだ。

- **72 グローバルオプションの基盤（`--root` と実行文脈の集約）** — 着手時の実測で
  `Cli` にグローバル引数が 1 つも無く、`run()` 9 箇所が位置引数を個別に取り、
  `MarkdownOptions` の構築が 8 箇所にコピーされていた。`--root <DIR>` を `GlobalArgs`
  （clap の `global = true` でサブコマンドの前後どちらでも書ける）に足し、実行文脈を
  `cx.rs` の `Cx` にまとめて各 `run()` の第 1 引数へ渡す。**`--root` 指定時は上方向探索を
  しない**（探索すると「指定したのに親の `yuzu.toml` を拾う」事故になる）。
  **`--root` は受け口 `Cx::new` で 1 回 `canonicalize`**（相対のまま流すと診断のパス表示まで
  相対で伝播し、ルート自身がシンボリックリンクだと `.yuzu` のリンク検査を通る build・dev
  だけが落ちる）。`.yuzu` のリンク検査の非対称は揃えない（書き込む側の事前条件で、
  読み取りコマンドまで落とすのは過剰）。指定先に `yuzu.toml` が無いときの
  `ConfigError::ConfigFileNotFound` は `ProjectRootNotFound` と別物で、文言に
  「上方向に探索」を含めない。`yuzu new --root` は明示エラー（既存プロジェクトを読まない
  唯一のコマンドで、黙殺しない）。`MarkdownOptions` の 8 箇所は
  `yuzu_render::markdown_options` へ集約した
- **73 出力の一貫性（`--format` と静粛モード）** — `--format` は lint と check だけ、
  `search` は `--json` の bool、ログ制御は `RUST_LOG` のみで v0.13 のビルド進捗ログを
  CLI から黙らせられなかった。`-q` / `-v` をグローバル引数に足し、引数のパースをログ
  初期化より先に動かして、フィルタの決定を `main.rs` の `log_filter` に集約。
  **CLI フラグは `RUST_LOG` より優先**（シェルに残った環境変数に黙って負けると
  「`-q` を付けたのに進捗が出る」になる）。**`-q` は info 以下だけ黙らせ warn は残す**
  （yuzu.toml の注意・ハイライト失敗・mermaid の構文エラーは黙らせると気づけない。
  標準出力の契約物と `fmt --check` の集計行は変えない）。`search --format {human,json}`
  を足し、**`--json` は `hide = true` の互換エイリアス**（`--format` との同時指定は矛盾
  エラー。優先順位を決めない）。`build --format` は広げない。検索の `Format` は診断の
  `diag::Format` と別 enum（検索に `github` は無い）。`GlobalArgs` に `next_display_order`
  を付けてヘルプで固有の引数の後ろへまとめた。**CI で既存の不具合が発覚**:
  `tracing_subscriber::fmt()` の `log_internal_errors` 既定 true が、stderr への書き込み
  失敗時に同じ stderr へ `eprintln!` して panic していた。`yuzu build 2>&1 | head` で
  再現し、`--force` は dist を作り直すので `_search` が消えたまま残る。
  `log_internal_errors(false)` で「書けなければ捨てる」（stdout の `out.rs` と同じ規律）。
  レビュー指摘 1 件: `conflicts_with` はサブコマンドの境界をまたぐ global 引数を検証しない
  （`yuzu -q build -v` が通る）ため、`Cli::parse_validated` のパース後検証で同じ clap
  エラー（終了コード 2）にした
- **74 shell 補完** — `yuzu completions <bash|zsh|fish|powershell|elvish>` を追加。
  判断は 3 点ともユーザ確認のうえ: **clap_complete を依存に入れる**（clap と同じ
  リポジトリの公式クレートで、default features の依存は clap だけ・MSRV 1.85 で workspace
  と同じ。凍結した設計判断は「clap derive ＋ clap_complete」に広げた）/ **実行時生成だけ**
  （リポジトリにもリリースアセットにも同梱しない。同梱するとオプション変更のたびに
  再生成が要り、クロスビルドのターゲットはランナーで実行できないので生成元も分かれる）/
  **動的補完はしない**（`unstable-dynamic` で API が安定しておらず、静的補完で足りないのは
  `--section` のセクション名と検索クエリだけ）。clap の定義 `Cli::command()` から生成する
  ので、単体テストは全シェルの出力にグローバル引数（`--quiet`）が入ることを見る
  （= 手書きではなく定義から生成している証拠）。プロジェクトを読まないので `--root` は
  `new` と同じ規律で明示エラー。docs ゲートはコードブロック内の文字列が syntect の span で
  分断されるため、見出し id で照合する
- **75 dogfooding** — docs のビルド・検証を `--root docs` に統一し、`cd docs` /
  `working-directory: docs` を ci.yml・docs.yml・docs-links.yml・`verify` スキル・
  docs の例から無くした（出力の参照は `docs/dist/`）。**両方通す形にはしない**
  （「どちらが正か」が曖昧になる。cwd からの上方向探索の経路は scaffold の e2e が
  `cd` して検証する）。`-q` は CI に付けない（進捗ログは落ちたときの切り分けに使う）。
  scaffold の deploy.yml には check ステップを足さず（利用者のデプロイが lint 違反で
  止まる挙動変更になる）、既存リポジトリの `docs/` へ生成した場合の案内
  （リポジトリルートの `.github/workflows/` へ移して `--root docs`）をコメントで足した。
  e2e に「`--root` 指定で cwd がプロジェクト外でも github 形式の注釈パスが
  `GITHUB_WORKSPACE` 相対になる」検査を追加（レビュー指摘 1 件: `cd` 後で cwd が
  プロジェクト内のままだったので、サブシェルで親へ移動してから相対 `--root` で実行する）

**教訓**: clap の `conflicts_with` はトップレベルとサブコマンドを別々に検証するので、
global 引数同士の排他は後検証が要る。tracing-subscriber の `fmt()` は既定で書き込み失敗を
stderr へ再報告するので、stderr が閉じた瞬間に panic する。どちらも「ライブラリの既定が
CLI の規約（終了コード・書けなければ捨てる）と食い違う」型の罠で、CI の e2e が最初の一致で
読み手を閉じる `grep -q` を使っていたことで表面化した。

**非互換**は無い。`search --json` は非表示の互換エイリアスとして残り、`RUST_LOG` も
従来どおり効く（`-q` / `-v` を付けたときだけ CLI フラグが優先する）。

</details>

<details>
<summary>完了済み: v0.16（Phase 68〜71）の内訳</summary>

軸は「**kabosu の TOML 1.0 完全対応**」。v0.14 で「設定ファイル用途のサブセット」として
切り出したまま crates.io へ公開していたが、TOML 1.0 全体を受理できないパーサは利用側で
「書ける TOML が分からない」摩擦になる。未対応 6 構文を実装し、公式 toml-test を通して
kabosu 0.2.0 を公開した。yuzu 本体の機能追加はしていない。Phase は lexer → 値型 →
構造 → 検証・公開の依存順で、各 Phase は着手時に判断点を決めてから実装し、
レビュー指摘（計 4 件）と fuzz の検出（1 件）を同じ PR で取り込んだ。

- **68 数値と文字列** — lexer が持っていた「TOML として妥当なリテラルか」の判定
  （`is_valid_float` 等）を値の構築へ昇格させ、float / 16,8,2 進整数 / 複数行文字列を
  受理する。判断は 2 点とも推奨案: `Decode for f64` は整数リテラルを受けない
  （型厳格。`String` / `bool` / `i64` と同じ規律）/ 正規化は `{:?}` の最短表現に `.` も
  `e` も無ければ `.0` を補い、`inf` / `-inf` / `nan`（符号は落とす）・`-0.0` は保持。
  進数整数は `Value::Integer` へ畳んで表記を保持しない。複数行文字列は
  `read_string_value` が単行 / 複数行 × basic / literal を振り分け、キー位置の `"""` は
  `MultilineStringAsKey`、閉じ直前の引用符 3 個以上は `TooManyQuotes`
- **69 日時** — 依存ゼロを保つため独自型（`Datetime` / `Date` / `Time` / `Offset`）を持ち、
  時刻演算・タイムゾーン変換・他の日時 crate への変換は持たない。判断は 3 点とも推奨案:
  参照実装と同型の 1 型で 4 種を表す（区別は `Datetime::kind`）/ 小数秒は 9 桁まで保持し
  10 桁目以降は切り捨て / オフセットは分単位の数値だけを持ち 0 は `Z` へ正規化。
  **フィールドは非公開でコンストラクタが範囲を検証する**ため、暦として存在しない日付を
  組み立てて不正な TOML を出力できない。妥当性の判定と値の構築は `parse_datetime_str` の
  1 実装で兼ねる（文法を 2 箇所に書くとズレる）。空白区切り（`1979-05-27 07:32:00`）は
  `read_scalar_blob` が「前が妥当な日付で後ろが `HH:`」のときだけ空白 1 個をまたぐ
- **70 インラインテーブルとテーブルの配列** — これで TOML 1.0 の全構文が揃った。
  判断は 2 点とも推奨案: 要素が全部テーブルの配列は `[[a]]` へ展開 / 到達不能になる
  `EncodeErrorKind::TableInArray` は削除。`TableOrigin` に `Inline`（閉じている）と
  `ArrayHeader` を追加し、**配列が `[[...]]` 由来かは「最後の要素が `ArrayHeader` 起源の
  テーブルか」で判定**する（`Value::Array` に印を足さずに済み、`a = [{...}]` は静的配列の
  まま）。ヘッダー経路は `walk_intermediates` / `can_descend` / `descend_mut` に分け、
  配列なら最後の要素へ降りるので `[a.b]` も `[[a.b]]` も直前の要素の中に入る。正規化は
  「自身の値 → ヘッダー形式」の 2 パスで、インラインテーブルはヘッダー形式で書けない位置
  （スカラーと混在した配列・配列の中の配列）だけで使う（ここを error にすると
  `a = [1, { b = 2 }]` が再エンコードできず fuzz の roundtrip が落ちる）。
  `UnsupportedFeature` と `ParseErrorKind::Unsupported` は中身が空になるので削除。
  レビュー指摘 3 件: dotted key で作ったテーブルは中間経路としては通れる
  （TOML 1.0 の `[fruit.apple.texture]` の例。v0.14 からの回帰で終端も中間も一律拒否して
  いた）/ インラインテーブルの深度はキー 1 段につき 1 / 空の `{}` `[]` で深度を消費しない
- **71 toml-test による検証と kabosu 0.2.0 公開** — 公式 toml-test の
  **valid 205 / invalid 474 を全通過**した。判断は 3 点とも推奨案:
  `scripts/vendor-toml-test.sh` で vendor（タグ＋アーカイブ sha256 固定。**タグはテスト
  スイートの版であって仕様の版ではない**ので、1.0 の選別は上流の `files-toml-1.0.0`）/
  期待値の tagged JSON は dev 依存の `serde_json` で読む / `Unsupported` は TOML 1.1 の
  案内へ転用。期待値との比較は**文字列ではなく値**で行う（float は `5e+22` と `5e22`、
  date-time は区切りやオフセットの表記が揺れる）。**toml-test が見つけたバグは 1 件** =
  コメントの中のタブ以外の制御文字を受理していた（`ControlCharInComment` を追加。
  単独の CR も不可で、CRLF の CR だけコメントの終わりとして扱う）。
  `Unsupported(TomlV11)` の対象は `\e` / `\xHH`・インラインテーブルの改行とコメントと
  末尾カンマ・秒を省略した時刻の 3 つで、**toml-test の「1.0 では invalid・1.1 では valid」
  で裏付けたものだけ**を入れる（引用符なしの非 ASCII キーは 1.1 でも許されないため、
  レビュー指摘で外した）。**fuzz が実バグを 1 件検出** = `[[a]]` はエンコーダ側で
  「配列＋要素テーブル」の 2 段なのに、パーサが現在セクションの深さを経路のセグメント数
  （1 段）で代用していて「パースできたのにエンコードできない」入力が作れた
  （`section_depth` で解決）

**教訓**: Phase 70〜71 で「パーサとエンコーダで深さの数え方がズレる」バグが 3 件出た
（インラインテーブル / 空のコンテナ / 配列ヘッダー）。うち 2 件はレビュー、1 件は fuzz が
見つけた。読み側と書き側で同じ量を別に数えている箇所は、必ず「出力できたのに読めない」
入力が作れる。

**非互換**は kabosu の API だけ（`UnsupportedFeature` と `EncodeErrorKind::TableInArray` の
削除、`Value` / `ValueKind` への variant 追加、`Datetime` 型の追加）。yuzu の利用者には
`yuzu.toml` に書ける構文が増えるだけで、既存の設定はそのまま読める。

</details>

<details>
<summary>完了済み: v0.15（Phase 64〜67）の内訳</summary>

軸は「**正しさ・堅牢性**」。v0.10.1 の外部コードレビューで「今回は入れない」と判断した
持ち越し 3 件（URL のパーセントエンコード全面対応 / `ServeDir` がシンボリックリンクを
辿る / `syntect.css` の無条件出力）は、どれも正しさの穴を規約や空ファイルで塞いでいる
状態のまま 5 版を越えていた。v0.14 で設定の正しさを整えたので、生成 URL・配信・検査の
正しさへ寄せ、候補に残していた外部リンク切れ検査も凍結方針（決定的・オフライン）と
衝突しない opt-in の形で入れた。各 Phase は着手時に判断点を決めてから実装し、
PR ごとの外部コードレビュー指摘（計 7 件）を同じ PR で取り込んだ。

- **64 URL のパーセントエンコード** — route → URL の変換点を `yuzu-core/src/urlpath.rs`
  の `encode_path` / `percent_decode` の対に 1 つ決め（呼ぶのは `UrlResolver::page_url` /
  `md_url` / `rewrite`・検索索引の `url`・`git.edit_url` の `{path}` の 4 箇所）、
  「ディスクは生・URL はエンコード」の境界で揃えた。非 ASCII もエンコードする（本文
  リンクは comrak の `escape_href` が既に `%XX` にしていて、ナビ・llms・sitemap・索引だけ
  生だった食い違いを解消。comrak は `%XX` を素通しするので二重にならない）。
  `'` `(` `)` `&` も属性・CommonMark のリンク先・実体参照を壊すのでエンコード側
  （llms.txt が `)` で壊れる潜在バグの修正）。著者がエンコード済みで書いた参照
  （`my%20page.md` / `/%E8%A8%AD…/` / aliases の `old%20name/`）はデコードして照合する =
  `yuzu fmt` が `<my page.md>` を `my%20page.md` へ正規化するため必須の判断で、alias
  `old%20name/` が 404 になる不具合も直った。`unsafe-page-path` は実ファイル名では `\` と
  制御文字だけに縮小し、設定・frontmatter 由来の route（合成ページ・aliases）は Windows の
  予約文字 `< > : " | ? *` を全 OS で拒否（レビュー指摘）。linkcheck の絶対・相対の分類は
  render と同じくデコード前の文字列で行う（レビュー指摘）。`CACHE_FORMAT_VERSION`
  21 → 22。ファイル名の `#` `?` へのリンクは `%23` `%3F` と書く以外にない（URL 構文上の
  制約）ことを docs に明記
- **65 配信とテーマ契約の堅牢化** — `preview` / `dev` / `build --watch` がシンボリック
  リンクを辿らない。tower-http 0.7 の `ServeDir` にはリンク追従を止めるオプションが無いので、
  公開されている `Backend` トレイトと `ServeDir::with_backend` で `TokioBackend` を包む
  `GuardedBackend` を yuzu-server に置き、`open` / `metadata` と 404 フォールバックの前に
  述語を通す。述語は `ServeOptions.path_guard` で cli が渡す（`WatchIgnore` と同型 =
  server → core の辺を作らない。中身は `yuzu_core::output::ensure_symlink_free` = 書き側と
  同じ検査で基点自身だけ許す読み側版。起点はプロジェクトルートで書き側と同じ =
  `output.dir = "alias/site"` の中間リンクも拒否。レビュー指摘）。判断: 遮断は 404 ＋
  warn ログ・既定 ON で設定キー無し・同期 lstat。`syntect.css` は
  `markdown.highlight.enabled` が有効なときだけ書き出し、`highlight_enabled` で
  `base.jinja` の `<link>` と同条件にした。テーマ上書きはデフォルトテーマ側の変更へ
  利用者が追随する契約を `guide/deploy.md` に明文化
- **66 外部リンク切れ検査（opt-in）** — `yuzu check --external-links` を付けたときだけ
  http / https の到達性を検査する。外部 URL 判定を `urlpath::is_external_url` /
  `is_http_url` の 1 実装へ寄せ、`check_links` は `LinkReport { diags, external }` で
  出現箇所を返す（core はネットワークに触れない）。判断: HTTP は **curl へ委譲**（cli の
  `commands/extlink.rs`。ureq + rustls は ring の C/asm と 20 超の crate を配布バイナリへ
  持ち込むので却下。8 並列・同一 URL は 1 回・curl が無ければ exit 2）/ 入口はフラグだけ /
  4xx（429 除く）だけ `external-link-broken`（warning・抑制可）で、DNS 失敗・タイムアウト・
  5xx・429 は診断にせず `summary.skipped`（加算キー）と集計行「スキップ N 件」へ =
  環境依存の失敗で CI を赤にしない。「ネットワーク I/O は既定経路に入れない」を凍結した
  設計判断に明文化。dogfooding で crates.io が `Accept: text/html` 無しでは 404 を返すと
  分かり Accept を付与。レビュー指摘 3 件: 未評価ルールの抑制を unused にしない
  （`LintOptions.unevaluated_rules`）/ curl のグロブ展開を `--globoff` で止める /
  判定できずスキップした URL への抑制も unused 判定を保留
  （`LintOptions.unevaluated_occurrences`）
- **67 dogfooding 改善** — docs の外部リンク検査を週次実行する `docs-links.yml` を新設
  （月曜 09:00 JST ＋ 手動。デプロイのゲートには入れない。初回手動実行は問題なし）/
  `preview` のリンク遮断を実バイナリ経由の e2e で固定。日本語ファイル名のページを docs に
  置く案は見送り（公開サイトに演出用ページを増やさない）、持ち越し候補は v0.16 以降へ。
  レビュー指摘: ci.yml の否定ゲート `! cmd` は `bash -e` でも止まらない（既存含む
  7 箇所を `if … exit 1` へ。CLAUDE.md の罠に追記）

</details>

<details>
<summary>完了済み: v0.14（Phase 62〜63）の内訳</summary>

軸は「**設定基盤の刷新 = TOML 化**」。設定は serde ＋ JSONC で読んでいたが、
serde の derive では位置付きの診断が組めず、未知キーの検出は
「`Config::default()` を JSON 化した既知キー木を別経路で走査する」二重実装
（Phase 47 / 60）で補っていた。列位置は取れず、重複キーは後勝ちで黙って上書きされ、
`lint.rules` のタイポ検出も既知キー木の非空 Default という間接的な仕掛けに
頼っていた。設定ファイルを TOML にし、パーサを依存ゼロの自作ライブラリ kabosu
として切り出すことで、span 付き診断・未知キーの方針（Warn / Deny / Ignore）・
正規化出力（envKey 用）を 1 実装で持つ。Phase 62 / 63 は設計書
（2026-08-16 確定）の「v0.1 の対応範囲」と「yuzu への統合」をそのまま切ったもの。

- **62 kabosu v0.1** — 依存ゼロ・純 Rust・`no_std + alloc`・Sans I/O・
  `#![forbid(unsafe_code)]` の TOML ライブラリを `crates/kabosu` に新設（yuzu 非依存）。
  対応範囲は TOML 1.0 のサブセット（bare / quoted / dotted key・標準テーブル・
  単行 basic / literal string・10 進整数・boolean・ネスト配列・コメント）で、
  float / date-time / 進数整数 / 複数行文字列 / inline table / array of tables は
  一般構文エラーにせず**位置付きの `Unsupported`** として返す（設定ファイル用途では
  「書き換え先を案内できる」ことが要点。ただし `Unsupported` は参照実装 = `toml`
  crate が受理する妥当なリテラルに限り、`1e` / `0xGG` / `1979-02-29` のような
  不正リテラルは `InvalidLiteral`）。キー・値・コメントすべてがバイト範囲の span を
  持ち、`KeyPath` は文字列へ平坦化しない。**手書き decode / encode**（derive なし）で、
  `TableDecoder` が必須 / 任意 / 既定値 / ネスト / 未知キー 3 方針を担い、型変換の
  診断は全件蓄積（エラーが 1 件でもあれば値を返さず、上限で省略された分も
  `has_errors` に数える）。正規化出力は同じ値から常に同じバイト列。検証ゲートは
  単体・corpus（valid / invalid / unsupported）・round-trip・正規化 snapshot・
  `toml` crate との差分テスト・fuzz 3 ターゲット（手動 workflow `fuzz.yml`）・
  CI の `msrv` ジョブ（Rust 1.85）・`thumbv7em-none-eabi` の no_std check・
  `cargo package` 後の依存ゼロ検査
- **63 yuzu-config の統合** — 設定を `yuzu.jsonc` から `yuzu.toml`（snake_case
  キー）へ全面移行し、yuzu-config の通常依存を kabosu だけにした（jsonc-parser は
  workspace からも消え、serde / serde_json / thiserror / tracing も yuzu-config から
  外れた）。**非互換を意図的に取る**: JSONC の互換読み込み・フォールバック・変換
  コマンドは作らない（2 形式の解釈を並走させない）。未知キーは Deny = 位置と
  「その階層の対応キー一覧」付きの設定エラー（exit 2）で、型不一致・選択肢外の値・
  `lint.rules` の未知 ID と一緒に全件蓄積して 1 回で出す。重複キーは TOML の構文
  エラー（先の定義の位置付き）。これで `config-unknown-key` / `config-duplicate-key`
  ルールは役目を終えて廃止（`config-path-outside-root` だけ残る）。`codec.rs` の
  `table_codec!` で「キー名 => フィールド」を 1 行ずつ定義し Decode / Encode を同時に
  生成する（集合がズレない。キーを足すときはここにも足す）。`.yuzu/settings.json` は
  代替なしで廃止し、envKey は `Config::to_toml()`（正規化出力）に替えた = 移行後の
  初回ビルドは全ページ再計算。yuzu-config はログを出さず、探索・読み込み・警告表示は
  yuzu-cli の `commands::load_project` に一本化。追随: scaffold の注釈付き
  `yuzu.toml`・docs 13 ページ（`reference/config.md` は TOML で全面書き換え）・
  `docs/yuzu.toml`（インクルード引用は 25〜45 行目）・ci.yml の e2e

</details>

<details>
<summary>完了済み: v0.13（Phase 58〜61）の内訳</summary>

- **58 ページ単位の抑制** — frontmatter `lintDisable` でそのページに限り warning
  ルールを抑制する（HTML コメント案は不採用 = fmt がバイト温存する構造化キーを
  選択。`CACHE_FORMAT_VERSION` 19 → 20）。土台として**ルール ID レジストリ**
  （`yuzu-core/src/rules.rs`。全ルールの ID・深刻度・抑制可否の唯一の定義。docs の
  ルール表との一致をテストで縛る = `SPEC_LANGS` と同型）と適用層（`suppress.rs`。
  check / lint / lint --fix が報告直前に通る単一の漏斗）を新設。抑制できるのは
  warning のみ（error は壊れた出力を防ぐ正・`config-*` はページ外・抑制機構自身の
  2 ルールも不可）。未知・抑制不可の名前は `invalid-lint-suppression`、発火しなかった
  抑制は `unused-lint-suppression` の warning（「黙って効かない」を
  `config-unknown-key` と同じ事故クラスとして扱う）。`--fix` は抑制箇所を書き換えず、
  集計行と `--format json` に抑制件数を追加
- **59 行単位の抑制** — `<!-- yuzu-lint-disable-next-line <rule…> -->` が「空行を
  飛ばした次の内容行」に限り抑制する（disable-line は語彙予約のみ）。収集は行走査
  ではなく comrak AST（HtmlBlock / HtmlInline）なので、コードブロック内の記法例は
  構造的に誤認しない（docs が実例をフェンスで安全に書ける根拠）。文字列解釈は
  `markdown/suppress_comment.rs` に一元化。fmt は対象行との密着形へ正規化
  （restore_yuzu_syntax 拡張 = comrak が HtmlBlock 後に挿入する空行を落とす）。
  閉じ忘れ・裸コメント・行途中・未知ディレクティブは invalid 警告で防御。
  出力 HTML・配信 .md・llms への素通しは仕様と割り切り（検索索引には入れない）。
  CACHE bump 不要
- **60 全ルールの enable/disable** — `lint.rules` を「ルール ID（kebab-case）→
  bool」のマップへ一般化し、`false` でプロジェクト全体無効化。「マップ化すると
  `config-unknown-key` の既知キー木でタイポ検出不能」という策定時の前提は
  **Default を「全 disableable ID → true」の非空マップにする**ことで覆した
  （タイポ・旧 camelCase キー・error 系 ID は行番号付き warning のまま）。
  無効化できる集合はレジストリの suppressible と同一（`DISABLEABLE_RULES` を
  yuzu-config に持ち双方向テストで縛る）。適用は `apply_suppressions` の漏斗一本
  （spec-warning にも同経路で効く。無効化中もルールの計算は走らせ漏斗で落とす =
  「無効化 N 件」の正確な集計と引き換えの意図的トレード）。旧 camelCase 3 キーは
  エイリアスなしで廃止（安全側）。severity 上書きは終了コード規約 0 / 1 / 2 と
  噛み合わないため off のみ
- **61 dogfooding 改善** — 選定 3 点。(1) **抑制記法の実運用**: GFM の表セルは
  行コメントで抑制できない（表の前に置いても対象はヘッダ行のみ。テストで仕様化）
  ため、docs の表 5 箇所は `lintDisable`（Phase 58）・scaffold の箇条書き 3 行は
  行コメント（Phase 59）と使い分けて両記法を dogfood。リスト項目は「1 行目
  ラベル文・2 行目コメント・3 行目例」の形が fmt 正規形（`- <!-- … -->` 同一行形は
  fmt が「`- `（末尾スペース）＋字下げ」へ書き換えるので不採用）。
  (2) **SSR 図のモバイル対応**: `max-width: 100%` の縮小（1571px 幅の図が 375px
  端末で文字 3px）をやめ、pre / table と同じ「等倍＋ figure 内横スクロール」へ
  （svg は block ＋ margin-inline: auto = inline のままだと中央寄せの左端が
  スクロール範囲外へ切れる。印刷は紙幅へ縮小のまま）。(3) **ROADMAP 整理**:
  キャッシュ保存の原子性が Phase 53 実装済みと持ち越し欄に二重記載だったのを解消
- **Phase 外** — ビルド進捗ログ（レンダ / 索引の 1 ページ 1 行・キャッシュヒット
  印付き・watch の「変更を検知」へ変更ファイル表示。`RUST_LOG` を初文書化）/
  comrak `format_commonmark` の既知バグ（引用等の入れ子内の順序付きリストが
  9 → 10 項目で桁が増えると prefix 計算がずれてパニック。0.54 でも未修正）を
  catch_unwind で防御し、該当ページは警告付きで原文へ縮退（fmt は整形スキップ /
  llms-full は原文の本文）

</details>

<details>
<summary>完了済み: v0.12（Phase 54〜57）の内訳</summary>

- **54 全文検索の結果専用ページ** — `?q=` / `?section=` を**状態の唯一の持ち主**とする
  結果ページを合成 `Page`（`GeneratedKind::Search`）として追加し、検索結果を URL で
  共有できるようにした。ドロップダウンは**無条件でサジェスト**（上位 5 件＋
  「すべての結果を見る」）へ格下げし、Phase 53 の遷移後復元（RESTORE_KEY）と
  絞り込みの sessionStorage 保持は削除（URL と状態の持ち主が二重になる事故の芽を摘む）。
  `Page.generated` は bool → `Option<GeneratedKind>` へ昇格（該当は実測 **18 箇所**。
  診断文面の設定キー名は `config_key()` が唯一の定義）し、集約の載せる / 載せないは
  `Page::in_nav / in_search_index / in_sitemap / emits_page_md` に集約（検索ページは
  nav・検索索引・llms・sitemap・ページ単位 .md すべてから除外。llms だけは合成時に
  `frontmatter.llms = false` を立てて既存フィルタに乗せる）。**既定は無効**
  （`search.page` 空）— `content/search.md` を持つ既存プロジェクトを route-conflict で
  壊さないため（scaffold と docs は有効にして配布）。wasm・mikan・インデックス
  フォーマットは不変で、表示件数は `search.pageSize` で決着（Phase 49 の保留分）
- **55 印刷 / PDF 対応** — ダーク定義（theme.css のダークブロック・syntect.css の
  ダークスコープ・cssVarsDark 注入）を **`@media screen` で画面専用化**し、印刷は
  常にライト（syntect のハイライトはリテラル色かつ theme.css より後に読まれるため、
  print 側からの上書きでは詳細度戦争になる。「theme.css だけで完結」の想定は
  yuzu-render css.rs に及んだ）。閉じた details は beforeprint 全開 / afterprint 復元
  （CSS では開けない。開いた分だけ記録して戻す）。タブは CSS のみで全パネル縦展開
  （ラベルは小見出し化）。表は display:table へ戻して thead のページ再掲と行単位の
  改ページ制御を回復。外部リンクのみ URL 併記。mermaid クライアント描画の印刷
  ライト化は**見送り**（beforeprint と非同期 mermaid.run() の競合で未描画の生ソースが
  紙に載る改悪リスク。既定の SSR は SVG 内 <style> の var() 参照で自動追従済み）
- **56 ナビと目次の規模対応** — サイドバーは **`<details>` 折りたたみのみ**
  （`nav.collapse` 既定 on。現在ページの祖先チェーンだけ open・JS ゼロ・summary 内
  リンクでテキスト = 遷移 / マーカー = 開閉）。プルーニングは不採用 — details は
  バイトを減らさないが、削減側は他セクションの子へのワンクリック到達を壊す。
  規模問題の本体は「現在地の迷子」で折りたたみが解決する。`NavCtx` は `open` を追加し
  **active の意味（完全一致）は不変**、毎ページの全ツリー DFS は `NavTrails`
  （ループ外 1 回の route → 祖先チェーン前計算）へ集約。TOC は入れ子化＋
  `theme.toc.levels`（既定 "2-3"）・`<nav>` 化・空 TOC は `:has()` でトラックごと
  畳む。**scrollspy の基準線が `scroll-padding-top` 参照のまま死んでいた既存バグ**
  （実測 66px ずれ）をアンカーの `scroll-margin-top` 実測へ修正。狭幅は Esc /
  ナビリンク / 外側クリックで閉じる最小改修。`nav.auto` は配線も削除もせず
  「予約・効果なし」へ文言を正直化（削除は既存プロジェクトへ未知キー警告が出る）
- **57 dogfooding 改善** — 選定は**サイト URL の更新のみ**（README 6・ROADMAP 2 に
  加え、調査で scaffold の getting-started.md にも 1 箇所発見 = `yuzu new` した全
  プロジェクトに旧 URL が配られていた）。残候補は v0.13 の Phase 61 へ持ち越し

> 策定時のメモ: `prefers-reduced-motion` は現状不要（theme.css に transition /
> animation が 0 件で空振りする。動きを足すときに同時に必要になる）。
> 「クライアント JS ゼロ」はサイト全体の凍結方針ではなく、実効的な規律は
> add-theme-asset スキルの「本文の描画は JS に依存させない＋ UI 補助は縮退可能な
> 外部 JS でよい」（v0.12 で外部 JS は 11 → 13 本になった）。

</details>

<details>
<summary>完了済み: v0.11（Phase 50〜53）の内訳</summary>

- **50 タブ / コードグループ** — 連続するフェンスの `tab="Rust"` を 1 グループへ束ね、
  radio + label + `order` の CSS で**タブ枚数の上限なくクライアント JS ゼロ**で切り替える。
  記法は 2 案を comrak 0.53 で実測したうえで**フェンス情報文字列**を採った。
  `block_directive`（`:::tabs`）案は「同じ長さのフェンスがネストできない」
  「info が丸ごと class に入るのでラベルには AST 介入が要る」「素のビューアで
  `:::` が文字列として見える」の 3 点で落ちた。**決め手はこの Phase の用途
  （言語別サンプル・OS 別手順）がどちらもコードブロックで、`block_directive` の
  唯一の優位点「コード以外もタブにできる」が効かないこと**（散文のタブが要るなら
  後から別記法として足せる。排他ではない）。フェンス案は `yuzu fmt` が情報文字列を
  逐語温存する契約（Phase 39）に乗るので fmt 側の追加作業がゼロ
- **51 Markdown 断片のインクルード** — ` ```include file="snippets/note.md" ` が
  断片を本文の AST へ展開する。共通の注意書き・免責文が複数ページに散って
  片方だけ古くなる問題への対処。**断片は散文専用**（見出し・図表キャプション・脚注・
  frontmatter を `include-error` で弾く）にしたのが設計の要で、これにより
  `extract_meta` は無展開のままでよく、**アンカー採番の 3 経路同期と meta キャッシュの
  無効化がそもそも発生しない**。展開が要るのは本文 HTML と検索の 2 経路だけ。
  入れ子は禁止（検索の deps ハッシュが入れ子の参照先を追えず、Phase 48 で直した
  「参照先を編集しても検索が古い」を再導入するため）。展開は従来の AST 走査より前
  （パス0）に置き、断片ノードがパス1 を通ることで URL 書き換え・ハイライト・
  折りたたみ・数式検出が追加コードなしで効く
- **52 用語集・略語** — `markdown.glossary.terms` に辞書を置くと、本文の Markdown を
  1 バイトも変えずに**ページ内の初出だけ**が `<abbr title>` になり、**用語集ページが
  自動生成**される。Markdown Extra の `*[API]: …` は素のビューアで定義行が見え、
  comrak に該当拡張も無い。**画像 alt の除外は整合性上の必須条件**（comrak は alt を
  生 HTML 不可の文脈で描くため `alt="&lt;abbr …"` に化ける）。見出しとリンクの除外は
  方針（初出を散文で消費させる）。適用は既存の AST 変換がすべて終わった後に回すことで、
  キャプション段落とコードブロックは `HtmlBlock` 化済み ＝ 除外が無料で成立する
  （前段で集めると、後で子を detach される段落へ `insert_before` して**置換が静かに消える**）。
  用語集ページは**合成 `Page` を `pages` へ混ぜる**方式で、nav・パンくず・sitemap・
  検索・route 衝突検査・孤児掃除が既存経路のまま効く。`Page.generated` を足して
  fmt / lint / `edit_url` から外し、**リンク検査ではリンク先としてだけ**有効にする
  （ガードが無いと `yuzu fmt` が実在しない `content/glossary.md` を作ってしまう）
- **53 dogfooding 改善** — 候補から 5 点を選定。**`cjk_friendly_emphasis`**
  （`**「重要」**です` の強調が効く。既存生成物への差分は実測ゼロ）/ **定義リスト**
  （`<dt>` は id を持たないので用語集ページの生成形は据え置き）/
  **検索結果のセクション絞り込み**（下記）/ **ポート衝突の案内と
  `build --watch` の `--port` / `--host`** / **キャッシュ保存の原子化**（`global.json` のみ）。
  絞り込みは区分を**ナビ第 1 階層**にして表示名と並びをサイドバーへ揃え、
  フィルタは BM25 スコアリングの**後**に適用する（前段で落とすと idf がグループ内 df に
  なって絞り込みの有無で順位が入れ替わり、ファセット件数も取れない）。
  **`FORMAT_VERSION` は据え置き** — `manifest.json` は毎回フェッチされるのに
  `search_bg.wasm` は固定 URL で HTTP キャッシュに残るため、上げると再デプロイ直後の
  再訪問者が「新 manifest ＋ 旧 wasm」で検索全停止になる。同じ理由で wasm は既存
  `search()` を変えず `searchIn()` を新設した。副産物として、外側クリックの判定が
  `ev.target.closest()` だったため**再描画で押した要素が DOM から外れると検索が閉じる**
  既存の不具合（「さらに N 件を表示」も踏んでいた）を `composedPath` で直した

</details>

<details>
<summary>完了済み: v0.10（Phase 46〜49）の内訳</summary>

- **46 診断の機械可読出力** — `yuzu check` / `lint` に `--format {human,json,github}` を追加（既定 human で従来の出力は不変）。
  **github 形式は GitHub Actions の注釈として PR の diff 行へ直接出す**。
  パスは `GITHUB_WORKSPACE` からの相対へ自動で付け替えるので、
  ワークフローが `cd docs` してから実行しても正しいファイルに紐づく（**これが無いと注釈が PR に出ない**のが実装上の要）。
  json は単一オブジェクト（`diagnostics` ＋ `summary`）で、
  **内部の `Diagnostic` に derive せず CLI 側に DTO を置いた**（`rel` の基点不明・非 UTF-8 での失敗・`fix` の置換文字列漏れ・`span` のネストを公開契約から切り離すため。
  yuzu-core は無改修）。
  注釈メッセージのエスケープは必須（`broken-link` が URL を生で埋め込むため `%` が実際に出る）。
  副次的に **`check` と `lint` の共通末尾を `diag::report` へ集約**し、`lint` のソート漏れも解消。
  **yuzu-cli 初のユニットテスト 13 本**を追加。あわせて全ルールのリファレンス（`reference/rules.md`。
  当時 16 ルール、現在 20）を新設し、ci.yml の docs 検証を `--format github` へ差し替えた
- **47 検証の網羅性** — `openapi` / `jsonschema` の `file:` 参照を `yuzu check` が検証するようにした（`spec-error` / `spec-warning`）。
  描画は「Err を返さない」方針でエラーボックスにして継続するため、
  **仕様ファイルを消す・壊しても終了コードは 0 のまま**だった。
  とくに `$ref` 先の失敗はエラーボックスにすらならず小さな注記へ縮退するので見落としやすい。
  検証は apispec パーサのある yuzu-render に置き（core に別実装を作ると解釈がズレる）、
  `file:` の解釈とファイル読みだけ core へ移して 1 実装を共有。
  **`yuzu.jsonc` のキーのタイポと重複も診断化**（`config-unknown-key` / `config-duplicate-key`）
  — 既知キー木は `Config::default()` の JSON 化で実行時に得るので手書き定数とのズレが起きず、
  `deny_unknown_fields` は使わない（古いバイナリが新しい設定で落ちる＝前方互換を壊すため）。
  設定ファイルは content の外にあるので `Diagnostic` に基点（`DiagBase`）
  を追加した（`rel` に `..` を入れると JSON の path 契約が壊れ GitHub 注釈も紐づかない）。
  あわせて Phase 46 の契約穴（tracing の既定 writer が stdout で `--format json` を汚す）を修正
- **48 watch・キャッシュの正しさ** — Phase 42（コンテンツインクルード）
  がプロジェクトルート監視へ広げた副作用 3 件を解消。
  ①**検索インデックスのキャッシュがページ source ハッシュだけで判定していた**ため、
  インクルード参照先だけを編集すると本文は更新されるのに**検索結果が古いまま**だった（本文 HTML は external_deps で非対象化済みなのに検索 tf は対象外）。
  参照先の内容ハッシュを**別フィールド**（`searchDepsSha256`）
  で持つ — `sourceHash` へ畳み込むとエントリが丸ごと作り直され、
  メタ・本文・llms まで巻き添えで毎ビルド全ミスになる。
  索引されない引用（`search.indexCode` 無効・特別レンダリング言語）はハッシュ対象から外し、
  フェンス情報文字列の解釈は core の `collect_include_specs` に寄せて check と 1 実装を共有 ②監視除外を **`build.watchIgnore`** で設定可能にした（既定 `**/target` / `**/node_modules`。
  従来は出力ディレクトリと隠しディレクトリだけで `target/` を丸ごと再帰監視していた）。
  glob の解釈は `input.ignore` と同じ core の `IgnoreMatcher` を通し、
  yuzu-server は yuzu-core を知らないまま**述語で受け取る**（凍結した依存グラフを守る）。
  判定は**パス自身＋祖先ディレクトリ**に対して行う — 実機確認で「`**/target/**` は `target/` の**作成イベント自体**に当たらず 1 回だけ再ビルドが走る」
  ことが判明したため。
  **除外はイベントのフィルタで監視登録自体は減らない**（notify にパス単位の除外が無い）
  ③**`yuzu dev` / `build --watch` が `yuzu.jsonc` の変更を取り込む**ようにした（従来は再ビルドもライブリロードも走るのに設定だけ効かず「設定ミスを疑う」
  で時間を溶かした）。`WatchBuild` が設定の持ち主になり、envKey が変わるのでセッションごと作り直す。
  壊れた JSONC では前回の設定で続行してプロセスを落とさない。
  ただし**監視・配信の前提に焼き付いた設定は起動時の値へ固定して警告する**（`output.dir` を差し替えると新しい出力先が監視除外から外れて無限ループになる。
  `baseUrl` / `dev.host` / `dev.port` / `dev.liveReload` / `build.watchIgnore` も同様）
- **49 dogfooding 改善** — 恒例のバッファ枠（ユーザ選定の 3 点＋小粒 1 件）
  : **①検索ドロップダウンの 10 件打ち止めを解消** — 末尾に「さらに N 件を表示（残り M 件）」
  行を置き、
  limit を増やして再クエリして**増えた分だけ追記描画**する（DOM を消さないのでスクロール位置と選択が保たれ、
  fragment fetch もクライアント側のメモ化で増分だけになる）。
  追記が正しいのは**エンジンの並びが (スコア降順, doc_id 昇順) の全順序で、
  limit を増やした結果が前回の厳密な接頭辞になる**ため。
  more 行は `<button>` ではなく **`role="option"`**（listbox に interactive を入れず Tab フォーカスを input に留める）
  で矢印キーの循環に含め、**キーボードだけで「続きがある」ことに気づける**。
  Enter は **IME ガード → more 行 → 遷移**の順（逆にすると Safari の確定 Enter で誤爆、
  分岐漏れは `href` が undefined で `/undefined` へ飛ぶ）。`search-ui.js` + `theme.css` だけで完結し、
  テンプレート無改修＝スナップショット・JS 無効時の挙動は不変。
  設定キーは足さない（v0.11 候補の検索結果ページと意味が衝突するため。
  件数を変えたい人はテーマ上書きで）
   **②`yuzu fmt --diff`** — unified diff を標準出力へ（`--check` を含意して書き換えない）。
  ヘッダはルート相対・`/` 区切り・タイムスタンプ無し・色無しで、
  **`> x.patch` → `patch -p1` がそのまま通る**ことを CI で縛る。
  集計行は stderr（`--format json` と同じ「stdout は契約物だけ」の規律）。
  diff 生成は `similar`（insta 経由で Cargo.lock に既存＝ロック不変・純 Rust）。
  `check` の `fmt` 診断には差分を載せず（github 形式は改行を `%0A` にするため巨大な 1 行注釈になる）
  メッセージから `--diff` へ誘導する **③scaffold の陳腐化を解消** — `index.md` の「5 図種」
  → 9（リポジトリ唯一の食い違いで、次ページには 9 と書いてあった）、機能表を現行へ、
  `snippets/greet.rs` を同梱して**インクルードの動く実例**（`lines=` は使わない = 行範囲の結合を雛形に持ち込まない）、
  `aliases` の実例でリダイレクト HTML が出る状態に、state 図を足して 9 図種そろえ、
  lint 節に規約系ルールとルール一覧への導線、
  `build.watchIgnore` のコメント例 **④SIGPIPE で panic しない** — `yuzu search … \| head` が `failed printing to stdout: Broken pipe`（終了コード 101）
  で落ちていた。
  `libc` で `SIG_DFL` に戻す案は**終了コード 141 が漏れて 0/1/2 規約が壊れる**ので採らず、
  標準出力を `out.rs` へ集約して **BrokenPipe は「以降の出力を捨てる合図」
  **として扱う（本来の 0/1/2 を保つ）。再発防止に `#![deny(clippy::print_stdout)]`。
  **回帰ゲートは 64KB 超の出力＋`head -c 1`＋`PIPESTATUS`**（パイプバッファに収まると EPIPE 自体が起きず空振りする）

</details>

<details>
<summary>完了済み: v0.9（Phase 42〜45）の内訳</summary>

- **42 コンテンツインクルード** — 実ソースファイルの一部をコードブロックへ埋め込む ` ```rust file="src/api.rs" lines=10-25 `（設計書とコードの乖離を防ぐ）。
  fence 情報文字列に `file=` / `lines=` を追加し（Phase 39 の `parse_fence_info` 基盤）、
  読み込みと行切り出しは `yuzu-core::include`（canonicalize でルート配下強制。
  描画・検索・check の 3 経路で共有）。`title` 省略時は `パス:行範囲` を自動キャプション、
  言語省略時は拡張子で syntect 構文を推定、行ハイライトは切り出し後の相対行。
  参照ページは既存 external_deps でキャッシュ非対象（参照先の変更が次ビルドで必ず反映）。
  不在・ルート外・行範囲外はエラーボックスでビルド継続＋`yuzu check` が `include-error` で報告、
  `lines=` 単独等の書き間違いは Phase 41 の `code-block-meta` lint が警告。
  **着手時の 3 判断**: 範囲指定は行番号のみ（region マーカーは不採用）/ 検索（`indexCode`）
  は展開・llms.txt は原文のまま（fmt 正規形との一致を保つ）
  / `yuzu dev` はプロジェクトルート監視へ変更（**出力ディレクトリと隠しディレクトリを除外する仕組みを watch に新設** = 除外なしでは再ビルドの無限ループになる）。
  `CACHE_FORMAT_VERSION` 10→11
- **43 図表番号と相互参照** — 図・表・コードの前後に置く**キャプション行**（`Figure: 説明 {#fig:label}`。
  日本語の `図:` / `表:` / `リスト:` も受理）でページ内自動採番し、本文から参照できるようにした。
  着手時判断: 記法はキャプション行方式（**素の Markdown ビューアでも壊れないただの段落とリンク**）
  / 採番はページ内連番（種別ごとに独立カウンタ）/ 対象は図・表・コードの 3 種。
  参照は空テキストリンク `[](#fig:label)` を「図 1」
  へ自動補完（テキスト付き `[この図](#fig:label)` は著者指定を尊重）。
  実装は `yuzu-core::markdown::crossref`（解釈・採番・HTML 化の単一実装）で、
  採番はメタ抽出（`Page.labels`）と本文 HTML 化の両方を同じ規則・文書順で回して一致させる。
  ラベルは linkcheck の有効アンカーに追加（切れは `broken-anchor`）、
  重複は lint の `duplicate-label` が警告。`CACHE_FORMAT_VERSION` 11→12。
  **AST 操作の注意**: comrak は `descendants()` のイテレート中に木構造を変えるとパニックするため、
  走査では置換対象を集めるだけにして適用は後段で行う（段落 → HtmlBlock 化では子ノードの切り離しも必要）
- **44 折りたたみ** — Admonition の種別直後に `-`（閉じた状態）/ `+`（開いた状態）
  を付けると `<details>` / `<details open>` で描画する（Obsidian callouts 互換。
  ネイティブ要素なのでクライアント JS 不要）。
  comrak は `[!NOTE]-` の `-` をタイトルの一部として渡してくるため、
  `yuzu-core::markdown::collapse` がマーカーを剥がして判定し、
  `<details>` 開始タグ + 中身 + 終了タグへ **AST 上で組み替える**（comrak に details 出力が無いため。
  Alert ノードの子を外へ移して自身は detach）。
  タイトル省略時は comrak と同じ既定ラベル（Note / Tip …）。
  テーマ CSS は既存の `.markdown-alert` 共通ルールがそのまま効くので summary のクリック領域だけ追加。
  折りたたみの中身は閉じていても HTML に含まれるため検索・llms.txt にそのまま収録される。
  `yuzu fmt` は `> [!NOTE] - タイトル` の形へ正規化するが解釈は不変・冪等（docs に注記）
- **45 dogfooding 改善** — 恒例のバッファ枠（ユーザ選定の 3 点）
  : **①折りたたみの自動展開** — 検索結果・目次・図表参照から `<details>` の中へアンカーで飛んだとき祖先を開いて該当箇所を見せる（`details-target.js`。
  プログレッシブエンハンスメントで JS 無効でも中身は HTML にある。
  ページ内検索の自動展開はブラウザ側の対応に委ねる = 閉じた details の中身は details 自身が隠すため `hidden=until-found` は効かない）。
  **②fmt 正規化の見た目改善** — `format_commonmark` は `#` を無条件にエスケープし（`{#fig:x}` → `{\#fig:x}`）
  Admonition のタイトル前に空白を入れる（`[!NOTE]-` → `[!NOTE] -`）。
  どちらも comrak 側にオプションが無いため、
  **fmt 出力に対象を絞った復元処理**（行末ラベルと Admonition マーカーだけ）
  を入れて書いた形を保つようにした（通常の `#` エスケープは従来どおり）。
  **③図表番号のサイト全体通し番号** — `markdown.crossref.numbering: "site"`（既定 `"page"`）
  でサイドバー表示順の通し番号にする。
  オフセット割り当ては nav とラベルの両方を持つ `build_site_model` で行い、
  先行ページの図表増減が後続ページの番号を変えるため routesKey にラベル個数を含めて本文キャッシュを無効化する。
  OG メタ・favicon は方針どおり対象外

</details>

<details>
<summary>完了済み: v0.8（Phase 39〜41）の内訳</summary>

- **39 コードブロックの拡充** — フェンス情報文字列を拡張し ` ```rust title="src/main.rs" {2,4-6} showLineNumbers ` の形で**ファイル名キャプション・行ハイライト・行番号**に対応。
  行番号のサイト既定は `markdown.highlight.lineNumbers`（既定 false）で、
  ブロック単位の `showLineNumbers` / `noLineNumbers` が優先。
  パースは `yuzu-core`（`markdown/fence.rs` の `parse_fence_info` = HTML 化と検索抽出の単一実装。
  `CodeBlockRenderer` trait に `CodeBlockMeta` を追加）、描画は `yuzu-render`（`highlight.rs`）。
  **全コードブロックを行 span 化**（syntect の一括 HTML を `split_lines_balanced` で行ごとに自己完結化 = 行またぎ scope は行末で閉じ次行頭で開き直す）
  し、
  キャプション = `<figcaption>`・行ハイライト = `hl` クラス・行番号 = CSS カウンタで**クライアント JS ゼロ維持**。
  改行は span 内に残すためコピーボタン（`code.textContent`）は改行を保ち、
  行番号・キャプションは混入しない。
  未知言語・言語なしでもメタか行番号指定があればエスケープ済みプレーン本文を同構造で描画（指定なしは従来どおりパーサ既定）。
  特別レンダリング言語（mermaid / openapi / jsonschema / math）はメタを無視。
  検索はコード本文だけを索引（メタ非混入）・`yuzu fmt` は情報文字列を逐語温存（冪等をテストで担保）
  ・`CACHE_FORMAT_VERSION` 8→9。scaffold と docs サイトに実例を追加
- **40 リダイレクト / エイリアス** — frontmatter `aliases`（旧 URL の配列。
  先頭 `/`・末尾スラッシュ省略は正規化で吸収）から、
  旧パスへのリダイレクト HTML（`redirect.jinja` = meta refresh + canonical + `noindex` + JS フォールバック。
  テーマ上書き可）をビルド時に生成（静的ホスティングにサーバリダイレクトが無いための定石）。
  リダイレクト先は `UrlResolver` 経由で baseUrl に追随。出力はマニフェストに記録され、
  エイリアス削除時は孤児掃除で自動的に消える。
  検証は `yuzu-core::validate_aliases` に集約（形式不正 `alias-invalid`・実ページ route / 他エイリアスとの衝突 `alias-conflict`）
  : `yuzu check` は draft 込みの全ソースでエラー報告（exit 1）、
  render_site は書き出し前に検証して中断（exit 2。実ページの上書き事故をレンダラ自身でも防ぐ）。
  エイリアスは検索・llms.txt の対象外で、
  linkcheck の有効ターゲットにも含めない（本文からエイリアス URL へのリンクは check が指摘 = 内部リンクは常に正 URL へ）。
  `KNOWN_KEYS` へ追加・`CACHE_FORMAT_VERSION` 9→10（CachedMeta の Frontmatter 変更）。
  docs サイトで実運用（`guide/lint/` → 品質チェックページ。ci.yml にゲート）
- **41 dogfooding 改善** — 恒例のバッファ枠（ユーザ選定の 3 点）
  : **①エイリアス診断の行番号** — `alias-invalid` / `alias-conflict` に frontmatter の該当行 span を付与（値の行 → `aliases:` キー行 → frontmatter 全体のフォールバック。
  `validate_aliases` が `MarkdownOptions` を受ける形に）。
  **②フェンス情報文字列のタイポ検出** — lint 新ルール `code-block-meta`（Warning・常時有効）
  : 未知トークン（`showLineNumber` 等のタイポ）
  ・`{2,x}` の解釈不能要素・コード行数を超える行ハイライト・特別レンダリング言語への表示メタ指定（無視される旨）
  を行番号付きで警告。描画は従来どおり寛容（挙動を変えるのは lint だけ。
  `parse_fence_info_detailed` で「何を無視したか」を返す）。
  **③sitemap.xml の自動生成** — baseUrl がフル URL のときだけ全ページを `<loc>` 絶対 URL で列挙（`git.lastUpdated` 有効なら `<lastmod>` 付き）。
  エイリアス・404 は載せず、`public/sitemap.xml` で上書き可・孤児掃除対象。
  **④（検証中に発見したバグ修正）
  `git.lastUpdated` がサブディレクトリ運用で全滅していた問題** — `git log --name-only` のパスはリポジトリルート相対のため、
  yuzu プロジェクトが git リポジトリのサブディレクトリにある場合（monorepo 内の docs/ 等）
  に content プレフィクスの除去が全ファイルで失敗し、日付が静かに空になっていた。
  `--relative` を追加してプロジェクトルート相対に揃えて修正（= 自ドキュメントサイトのフッター最終更新日と sitemap の `<lastmod>` はこの修正で初めて機能）。
  OG メタ・favicon は方針どおり対象外

</details>

<details>
<summary>完了済み: v0.7（Phase 36〜38）の内訳</summary>

- **36 yuzu 自身のドキュメントサイト公開** — dogfooding の総仕上げとして、
  yuzu 自身のドキュメントを yuzu で書いて GitHub Pages に公開（https://ai.implementer.net/yuzu/ ）。
  `docs/` をこのリポジトリ自身の yuzu プロジェクトにし（`docs/yuzu.jsonc` ＋ content 16 ページ: トップ＋ガイド 9・リファレンス 3・開発 3。
  現在は 17 ページ）、README をページ階層へ再構成。
  主要機能を実運用で使用: tankan SSR（9 図種ギャラリー＋ワークスペース依存図。
  フォールバック 0 を CI でゲート）・OpenAPI（インライン＋ `file: specs/sample-api.yaml` 参照）
  ・数式・検索（`indexCode` / `synonyms` / `lint.terms` クエリ拡張を有効化）
  ・`lint.maxDirectoryDepth`・git 連携メタ（`fetch-depth: 0` で lastUpdated）。
  デプロイは `.github/workflows/docs.yml`（main push で自前 release バイナリをビルド → `yuzu check` 品質ゲート → `--base-url` に Pages のフル URL を注入 = llms.txt が絶対 URL → Pages へ配置）。
  ci.yml にも docs の check・build・SSR フォールバック検出を追加し、壊れた原稿はマージ前に検出する
- **37 配布整備（バイナリ配布）** — 当初案は全クレートの依存順 crates.io 公開だったが、
  着手時調査で `yuzu`・`yuzu-core` の名前が crates.io 上の別プロジェクトに取得済みと判明（crates.io に namespace はなく、
  公開には依存クロージャ全公開が必須 = 部分公開は不可）。
  公開単位の検討の結果 **crates.io は今回使わない**と決定し、
  将来 tankan・検索スタック（yuzu-index-format）を切り離し公開した後に、
  それらへ依存する形で yuzu 本体を公開する構想へ再定義（v0.8 以降候補へ）。
  誤公開防止に全 10 crate へ `publish = false` を明示。
  バイナリ配布は tag push トリガーの `.github/workflows/release.yml`（手書き matrix + gh CLI・サードパーティアクション不使用）
  : タグ整合ガード（`v` + workspace バージョン一致・main 包含 = CI 済み担保）
  → macOS arm64/x64（arm64 runner からクロス）・Linux x64（ubuntu-22.04 = glibc 2.35 基準）
  ・Windows x64 を `--release --locked` ビルド → `--version` smoke → draft Release へ集約 → SHA256SUMS 添付 → 公開。
  部分失敗は Re-run failed jobs だけで復旧（--clobber + draft 非公開）。
  workflow_dispatch でタグなし検証可。
  README / docs のインストール手順をバイナリ + `cargo install --git` へ更新
- **38 tankan の分離公開** — Mermaid 互換 SSR だけを求める非 yuzu ユーザーへの訴求が目的。
  着手時判断で **monorepo のまま crates.io 単独公開**に決定（リポジトリ分離は開発の往復コストが恒常的に増えるため、
  需要を見て後日判断。後からの分離はいつでも可能）。
  tankan を **workspace と独立のバージョン 0.1.0** へ切り替え（yuzu のリリースと非同期に tankan の変更時だけ版を上げる）、
  `publish = false` を除去し crates.io メタデータを整備（description は英語化・keywords / categories・`readme`）。
  README の対応状況表を現行化（mindmap・timeline 追加、state / ER / class のスタイル構文対応を反映、
  `cargo add tankan` 導線）。ci.yml に `cargo package --locked -p tankan` ゲートを追加し、
  CLAUDE.md に tankan の公開手順を記録。実公開は `cargo publish -p tankan`（ユーザ実行）

</details>

<details>
<summary>完了済み: v0.6（Phase 30〜35）の内訳</summary>

- **30 検索インデックスの位置情報化（フォーマット v3）
  ** — postings に term の出現位置（セクション内トークン位置の delta varint 列。
  tf は見出し重み付きで出現数と一致しないため件数 varint を明示）を追加し `FORMAT_VERSION` 2→3。
  フィールド間（タイトル/見出し/本文）に位置ギャップを挟んで偽隣接を防ぐ。
  エンジンは位置を読み飛ばすだけで挙動不変（BM25 据え置き）＝フレーズ照合の土台のみ。
  `CachedSection` の変更に伴い `CACHE_FORMAT_VERSION` も上げる。
  **サイズ実測ゲート**: `dist/_search` 合計（素/gzip）の現行比を計測し「静的ホスティングだけで動く」
  方針と照合 → **通過**（scaffold 2 ページ: 合計 gzip +0.3%・語彙が極端に密な合成 301 ページ: 合計 gzip +14.0%〔1.18MB→1.34MB。
  postings 小計は 7.6KB→173KB〕。Phase 28 で見送った 9〜35 倍とは桁違いに小さい）。
  v2/v3 で `yuzu search` の結果はスコアまで完全一致を確認。wasm 再 vendor 済み
- **31 フレーズ検索（クエリ照合＋UI）
  ** — `"..."` 引用符でフレーズ指定（**引用符なしの既定挙動は不変**。全角・カーリー引用符も受理、
  閉じ忘れは末尾まで）。引用部はトークナイズ→位置の隣接照合で **filter**（含まない doc を除外。
  スコア加点は構成 term の BM25 が担う）。タイポ・同義語展開の対象外＝完全一致のみで、
  語彙に無いフレーズは 0 件。セクションまたぎ非対応。
  抜粋・ハイライトはフレーズ全体を 1 needle ＋隣接マージで 1 まとまりにマーク。
  実装は SearchEngine（yuzu-index-format）1 箇所で native/wasm 共有、
  CI e2e にフレーズ実ヒット・逆順 0 件の検証を追加、wasm 再 vendor 済み（481→492KB）
- **32 ビルドのページ並列化（render）
  ** — `render_site` のページループ（本文 HTML 生成〜テンプレート〜書き出し）を rayon で並列化。
  前提リファクタとしてハイライタのページ内状態をページローカルな `PageCodeRenderer` へ分離（`Cell` の `!Sync` が誤共有をコンパイル時に防ぐ）。
  集約（nav / llms / 404 / アセット）は直列のまま＝層構造不変。
  **決定性ゲート通過**: スレッド数 1/N・並列化前バイナリとの `diff -r` バイト同一。
  実測（release・--force）
  : render 支配のコーパス（201 ページ・ハイライト 1,200 ブロック＋mermaid SSR 200 図）
  で **2.07s → 0.69s（3.0 倍）**、
  テキスト主体 301 ページは 0.53s → 0.48s（トークナイズ支配 = Phase 33 の領分）。
  rayon は「凍結した設計判断」表へ追記
- **33 ビルドのページ並列化（index）
  ＋実測** — 検索インデックスのページごとトークナイズ（compute_sections）を rayon 並列化。
  キャッシュ判定を先行パスに分け、
  miss があるときだけトークナイザを 1 回構築して `&Tokenizer` を共有（vaporetto Predictor は `Sync`＝コンパイルで確認）。
  集約（doc_id 採番・postings・fst）
  はページ順の直列のままで決定性維持（スレッド 1/N・改修前バイナリと `diff -r` バイト同一）。
  **実測（release・M 系 Mac）
  **: テキスト主体 301 ページのフル 0.54s→0.41s・1,001 ページのフル 1.6s→1.1s（1 スレッド比。
  無変更 0.33s・1 ページ編集 0.39s）。render 支配なら Phase 32 の 3.0 倍が効く。
  残る直列部はメタ抽出（comrak）・モデル展開・fst/書き出し
- **34 dogfooding 改善** — 恒例のバッファ枠: **近接ブースト**（引用符なしの複数語クエリで、
  クエリ順に隣接出現するページを ×1.2/ペア のスコアで上位へ。
  フレーズ照合と同じ位置ロジックの soft 版で、ヒット集合は不変・タイポ/同義語展開語は対象外）
  ・**フレーズ検索の発見性**（検索ドロップダウン末尾に `"..."` 構文のヒントを常時表示。
  引用符使用時は消える）・**ビルド時間の表示**（`build`/`dev` の完了ログに elapsed を追加。
  並列化の効果が見える）。OG メタ・favicon は今回も見送り
- **35 検索スタックのライブラリ化＋OPFS キャッシュ** — 外部記事（DuckDB-Wasm/Lindera-Wasm/OPFS 構成のオフライン検索）
  を受けて調査した結果、トークナイザ差し替えは Phase 28 の却下理由（転送量 9〜35 倍）
  がそのまま当てはまるため**見送り、vaporetto＋自作 BM25 エンジンは維持**。
  代わりに (1) 集約ロジック（doc_id 採番・postings・fst・シャード分割・manifest 構築）
  を `yuzu-index`（yuzu-core 依存）から `yuzu-index-format::build`（yuzu-* 非依存）へ移設し、
  tankan と同水準の「分離可能な設計」を検索スタックにも適用、
  (2) `Manifest` に `contentHash`（terms.fst＋全シャード＋モデルバイトの sha256、
  `#[serde(default)]` で後方互換）を追加し、ブラウザ側 OPFS（Origin Private File System）
  キャッシュの版管理に使用。
  フェッチ・OPFS・wasm 起動のオーケストレーションは `crates/yuzu-search-wasm/js/search-client.js`＋汎用ブロブキャッシュ `opfs-cache.js`（新規、
  DOM 非依存）に切り出し、テーマの `search-ui.js` は DOM/UX 層に純化。
  OPFS は contentHash 不一致 or 非対応環境で即座にフェッチのみ経路へフォールバック（`yuzu search` ネイティブ CLI は無関係・無改修）。
  **サイズ実測ゲート**: scaffold 2 ページで `dist/_search` 合計が raw 922,722→931,133B（+0.91%）
  ・gzip 626,774→630,538B（+0.60%）。
  新規 JS は語彙量に依存しない固定コスト（`search-client.js` 4.9KB＋`opfs-cache.js` 2.7KB）で、
  `search_bg.wasm` は 494KB のまま実質不変（Cargo 依存・エクスポート API を変えていないため）。
  決定性テスト（`content_hash` は同一入力で同一値・内容変更で別値）を追加

</details>

<details>
<summary>完了済み: v0.5（Phase 24〜29）の内訳</summary>

- **24 tankan スタイル構文の全図種展開** — flowchart で対応した `classDef` / `class` / `:::` / `style`（＋fill 明度からのラベル色自動選択）
  を **state / ER / class 図**へ展開。適用先は状態ボックス・エンティティ・クラスボックスで、
  色付きボックスはタイトル帯含め全体を塗り全テキストを自動読みやすい色に。
  共通ロジックは `tankan::common::style` に集約。
  class 図は宣言の `class` と衝突しないよう一括適用を `cssClass` に
- **25 検索: コードブロックの opt-in インデックス** — `search.indexCode`（既定 off）
  でフェンスコードブロック本文を検索対象に追加。関数名・設定キーで設計書を引ける。
  tf 重みは本文と同じ 1・コードは抜粋にも出す（merge）
  ・特別レンダリングされる言語（mermaid / openapi / jsonschema / math。
  無効化してプレーン表示なら索引対象）は除外・インデントコードは対象外・llms.txt には非混入。
  envKey が on/off を拾いキャッシュ自動無効化
- **26 OpenAPI レンダリングの拡充** — Swagger 2.0 対応（`definitions` の `$ref` は既存機構で解決・`in: body` はリクエストボディ表示・responses 直下の `schema`・`produces`/`consumes` のメディアタイプ表示は operation が top-level を上書き。
  host/basePath 等は非表示）と、
  **全スキーマ一覧の描画**（`components/schemas` / `definitions` を文書末尾に閉じた details で。
  操作から参照されないスキーマも読める）。2.0 分岐は `SpecVersion::V2` に隔離し 3.x パスは挙動不変
- **27 tankan 新図種** — **mindmap と timeline** を SSR 追加。
  mindmap は中央ルート左右振り分けの tidy tree（インデント階層パース・7 形状・ブランチごとのパレット色）、
  timeline は等間隔カラム＋セクション帯＋イベント縦積み。
  幅ベースの自動折返し `wrap_text` を common に新設（日本語は文字単位・ASCII は単語境界）。
  I/O なし・時刻非依存の設計原則は維持、corpus 11 本＋スナップショット 6 枚
- **28 形態素トークナイザ PoC** — vibrato / lindera への差し替えを実測し（wasm サイズ・精度・速度・辞書配布）、
  **見送り = 現行 vaporetto + SUW 継続を決定**。
  根拠: 差し替えは合計転送量が現行 ≈450KB の 9〜35 倍（vibrato+ipadic ≈7.8MB / lindera embed-ipadic は wasm 58MB・gzip 15.8MB）
  で「静的ホスティングだけで動く」方針と衝突。精度改善は辞書語の 1 語化に限られ、
  ipadic の誤分割（ワークス/ペース）やカタカナ連結による部分語 recall 低下も確認。
  SUW 細分割の弱点は同義語・タイポ機構（Phase 20/21）で緩和済み。
  v0.6 のフレーズ検索はトークナイザ据え置きで位置情報インデックスのみで実現する
- **29 dogfooding 改善** — 実運用の不満の一括解消（バッファ枠）
  : **404 ページの生成**（テーマ統合・検索ボックス付き `404.html`。
  Pages デプロイ雛形同梱なのに直リンク切れが素の 404 だった穴。
  `public/404.html` で上書き可・`preview`/`dev` も 404 ステータスで配信）
  と **`yuzu lint --fix`**（表記ゆれ lint は変換候補まで出すのに適用が手作業だった穴。
  全角英数字・半角カナ・`lint.terms`・長音符ゆれ多数派を自動適用。
  冪等・mtime 温存・同数タイは報告のみ）

</details>

<details>
<summary>完了済み: v0.4（Phase 19〜23）の内訳</summary>

- **19 表記ゆれ lint の組み込みルール** — `fullwidth-alphanumeric`（全角英数字。
  半角の変換候補付き）・`halfwidth-kana`（半角カナ。濁点合成込みの変換候補付き）
  ・`katakana-choon`（長音符ゆれの混在をプロジェクト横断の多数決で検出。少数派の出現箇所に警告）。
  既定有効・`lint.rules` でルール単位の無効化可
- **20 検索の用語ゆれ・同義語対応** — `lint.terms` ＋ `search.synonyms` を manifest 経由でクエリ拡張に使用（同義語 = weight 1.0、
  変形上限 8）。ハイライトも同義語側に対応。実装は SearchEngine（yuzu-index-format）
  1 箇所で native/wasm 共有、wasm 再 vendor 済み
- **21 検索 UX の磨き込み** — **日本語タイポトレランスの修正**（levenshtein_automata の文字単位 DFA へ置換。
  CI e2e も実ヒットを検証するよう強化）＋検索 UI の改善: 結果件数表示（`search_with_total`）
  ・IME 変換中の検索抑制とキー競合回避・ローディング表示・未選択 Enter で先頭ヒットへ・aria-selected / aria-activedescendant の同期
- **22 OpenAPI / JSON Schema レンダリング** — ` ```openapi ` / ` ```jsonschema ` ブロックのビルド時 SSR（自前実装・JS ゼロ・テーマ統合）。
  インラインと `file:` 参照（ルート相対・ルート外拒否）の両対応、`$ref` ローカル解決＋循環ガード、
  参照ページはキャッシュ非対象で仕様変更が即反映。失敗はエラーボックスでビルド継続
- **23 dogfooding 改善** — 積み残しの一括解消（バッファ枠）
  : tankan flowchart のスタイル構文 SSR（`classDef` / `class` / `:::` / `style`）
  ・OpenAPI のプロジェクト内ファイル間 `$ref` 解決（参照元ファイル相対・ルート外拒否・参照ページはキャッシュ非対象）
  ・小粒の磨き込み（trace メソッド・description 二重表示修正・ドキュメント陳腐化）。
  リリース後の v0.4.1 で content 同伴アセット（ページ横の画像）の自動コピーと相対参照の URL 解決を追加

</details>

<details>
<summary>完了済み: v0.3（Phase 13〜18）の内訳</summary>

- **13 執筆の即効改善** — draft プレビュー（`dev --drafts` / `build --drafts` で下書きをバナー付き表示、
  通常ビルドに戻すと出力は自動掃除）
  ・Mermaid client 描画のダークモード切替時の再描画（既知の制限の解消）
  ・テーマ CSS 変数の設定化（`theme.cssVars` / `cssVarsDark`。値の検証込み）
- **14 ページ単位 .md 配信とページコピー** — 各ページの原文 Markdown を `dist/<route>.md` に配信して llms.txt を `.md` リンク化（vitepress / docusaurus プラグインで優勢の形式）
  ＋各ページに「Markdown をコピー」ボタンと `.md` リンク（fetch → クリップボード。
  コードコピーと同じプログレッシブエンハンスメント）
- **15 日本語 lint: 用語統一** — `lint.terms` のプロジェクト用語辞書による用語統一チェック（`term-variant`）
  を `yuzu lint` / `check` に統合。本文・見出し・リンクラベルを行番号・列番号付きで報告し、
  コード・URL・正表記の部分一致は対象外。組み込みルール（全角/半角等）は実運用の需要を見て拡張
- **16 tankan 図種追加** — 設計書頻出の **class 図**（3 区画ボックス・関係 8 種・多重度・ジェネリクス・アノテーション）
  と **pie**（showData・凡例・CSS 変数パレット）を SSR 対応。
  corpus 13 本＋スナップショット＋wasm32 担保
- **17 git 連携メタ** — `git.lastUpdated`（1 回の git log で全ページの最終コミット日を収集しフッター表示）
  ・`git.editUrl`（`{path}` 置換の編集リンク）。git 実行は cli 層のみ（render はデータ注入）で、
  git 不在・未コミットは表示なしに縮退
- **18 dogfooding 改善** — 実運用で踏んだ不満の解消: **JSONC 重複キーの警告**（後勝ちで設定が黙って無視される事故の検出。
  `site.title` 形式のパス付き）
  と **`yuzu dev --host` / `preview --host`**（コンテナ内から 0.0.0.0 で配信する用途。設定より優先）

</details>

<details>
<summary>完了済み: v0.2（Phase 7〜12）の内訳</summary>

- **7 執筆表現** — Admonition（`> [!NOTE]`、comrak alerts 拡張＋テーマ CSS）
  ・脚注（footnotes 拡張）・コードブロックのコピーボタン（プログレッシブエンハンスメント JS）。
  fmt / llms.txt との整合（format_commonmark の出力確認）込み
- **8 数式** — comrak math（`$...$` / `$$...$$`）→ KaTeX 描画。
  クライアント描画か SSR かの設計判断・vendor 資産の同梱方針を含む
- **9 ページナビ** — 前/次ページリンク（nav 順から導出）＋階層パンくず。
  テンプレート＋nav モデルの拡張
- **10 検索セクション単位化** — fragment を見出し単位に分割して `#アンカー` へ直接ジャンプ＋クエリ一致箇所周辺の動的抜粋。
  index フォーマット変更のため wasm/native トークナイザ整合制約に注意
- **11 デプロイ雛形** — GitHub Pages デプロイ用 Actions ワークフローを `yuzu new` の scaffold に同梱（baseUrl 設定の導線込み）
- **12 インクリメンタルビルド** — `.yuzu/cache/` のページ単位キャッシュで build / dev の再ビルドを短縮（常時有効・`--force` で全再計算）。
  未変更出力は書き込みスキップ（mtime 温存）＋削除ページの孤児出力をマニフェスト差分で掃除

</details>

## レビューと見直しの記録

v0.10.1・10-04・10-07・10-12 のレビューと見直しの記録（判断の根拠ごと残す）。未着手（⬜）の項目は
すべて ROADMAP.md の「レビューからの持ち越し（未着手）」に写してある（10-12 の R6・R7・R8・R10 と
v0.10.1 の開発コンテナのインストーラは中身ごと、10-04・10-07 の分は見出しだけ。10-07 の F1・F7 は
「10-07 見直しからの候補」）。今の状態はそちらで管理する。

### v0.10.1 レビューの持ち越し

v0.10.1（外部コードレビュー対応）で「今回は入れない」と判断したもの。
**判断の根拠ごと残す**（同じ検討を繰り返さないため）。

- ✅ **URL のパーセントエンコード全面対応** — v0.15 Phase 64 で実装済み
  （内訳は下の「完了済み: v0.15」）
- ✅ **`syntect.css` の無条件出力** / **`ServeDir` が dist 内のリンクを辿る** —
  v0.15 Phase 65 で実装済み
- ✅ **キャッシュ保存の原子性** — v0.11 Phase 53 で実装済み
  - `write_atomic_under` が global.json のみ tmp → rename = 当時の見積もりどおり
    安価な側だけ（詳細は v0.11 の内訳）
- ⬜ **`.devcontainer/post-create.sh` の Claude Code インストーラ** — 取得した
  `install.sh` を検証せず bash へ渡している
  - 緩和されている点: **インストーラ自身がダウンロードしたバイナリを SHA-256 検証する**
    （バージョンごとの `manifest.json` の値と照合し、不一致なら削除して終了）
  - 残るギャップ: スクリプトの TOFU のみ
  - 固定を見送った理由: `install.sh` に公開チェックサムが無く、ベンダ更新のたびに
    devcontainer のビルドが壊れる
  - 着手するなら: バージョン指定（`bash -s -- <version>`）は可能なのでそこから

### 10-04 見直しの持ち越し

**概要**: 10-04 にプロジェクト全体を上級プログラマー・上級マネージャー・一般利用者の
3 つの視点で見直した結果のうち、v0.18 Phase 77 で直した 6 件以外の指摘。
3 人とも「作りの規律は高い」と評価したうえで、配布物の体裁（ライセンス表記・
脆弱性窓口）・利用者の体験と docs の食い違い・1 人運用の持続性・露出に穴がある、
という見立てで一致した。優先度は「配布物として必要なもの」→「利用者の体験と docs」→
「運用と持続性」→「急がないコード整理」の順（3 人の合意）。

各項目は「現状（根拠）・対処案・工数（小 / 中 / 大）」の順に書く。根拠のうち、
コード・ファイル・`gh` の結果で確かめたものは断定し、確かめていないものは
**未確認**と書く。ファイルの行番号は 10-04（Phase 77 マージ後）時点。

v0.19 で扱う項目は取り消し線にして移動先の Phase を書いた。現状は 10-06 時点で
測り直し、詳細とともに各 Phase 節へ移した（v0.19 のリリース後、各 Phase 節は「これまでの
リリース」の「完了済み: v0.19」に要約した）。
v0.20 で扱う項目も同じく取り消し線にして移動先の Phase を書き、10-14 に現状を確かめ直して
詳細を各 Phase 節へ移した。

#### 配布物として必要なもの

4 件とも v0.18.1 と v0.19 の Phase 81・82 へ移した。

- ~~**第三者ライセンスの表記が配布物に無い**~~ → v0.19 Phase 81
- ~~**vendor 資産の更新メモが公開サイトに配信されている**~~ → v0.19 Phase 81
- ~~**脆弱性の窓口と監視が無い**~~ → v0.19 Phase 82（見直しの時点で未確認だった
  mermaid のセキュリティ修正は、10-06 に勧告 5 件が該当すると確かめた。KaTeX も 1 件。
  この 2 つの更新は v0.18.1 で先に出した）
- ~~**tankan の修正（Phase 77）が crates.io に出ていない**~~ → v0.19 Phase 81

#### 利用者の体験と docs

- ~~**build が壊れたページを黙って出す**~~ → v0.19 Phase 85
- ~~**docs と雛形の設定の書き方が TOML になっていない**~~ → v0.19 Phase 84
- ~~**frontmatter の型エラーが英語で、1 件ずつ、行番号がずれる**~~ → v0.20 Phase 88（YAML パーサの置き換えと一緒に扱う）
- ~~**手元の Markdown フォルダから始める方法が書かれていない**~~ → v0.19 Phase 84
  （原稿が 0 件の build の警告は Phase 85）
- ~~**dist をファイルとして直接開けないことが書かれていない**~~ → v0.19 Phase 84
- ~~**雛形のナビが不自然**~~ → v0.19 Phase 84
- ~~**検索で 2 文字の語に無関係な結果が混ざる**~~ → v0.20 Phase 89（10-14 に「単語」では再現しなかった）
- ~~**細かな分かりにくさ**~~ → ログ・ヘルプ・雛形の README 等は v0.19 Phase 84・85、ページ数の食い違い・「抑制 3 件」・雛形の原稿は v0.20 Phase 91

#### 運用と持続性

- ⬜ **権限と知識が 1 人に集中している**（工数: 小）
  - org のメンバーも、tankan / mikan / kabosu の crates.io の owner も 1 人
    （見直し時に確認）。main にブランチ保護も ruleset も無い（`gh api` で確認）
  - 開発コンテナの任意の OTEL 設定（New Relic への送信）が個人の環境に固定されている。
    1Password の Vault 名・項目名を `scripts/dev-container.sh` に直書きしている。
    なお開発コンテナ自体は apple container 専用ではなく（`scripts/dev-container.sh` は
    docker にも対応し、`.devcontainer/devcontainer.json` にも Docker 経路がある）、
    キーが取れなければテレメトリを無効にして続行するので、他の人の開発を妨げはしない
    （PR #23 のレビュー指摘で記述を限定）
  - 対処案: crates.io に 2 人目の owner（GitHub team）/ main の保護（必須チェック
    `check` / `msrv`）/ OTEL 用の 1Password の項目名を環境変数で差し替え可能にする
- ~~**運用文書の古い記述**~~ → v0.20 Phase 93（release スキルの記述は 10-14 に解消を確認）
- ⬜ **0.x の互換性方針・CHANGELOG・アップグレードガイドが無い**（工数: 小）
  - パッチ版の v0.10.1 に非互換の変更が入っていた。v0.14 の TOML 移行の手順は
    リリースノートにしかなく、docs に無い。リリースノートは内部実装の説明が多く、
    利用者に関係する変更が埋もれる
  - 対処案: docs に「互換性の方針と移行手順」1 ページ / リリースノートを
    「利用者への影響」と「内部」に分ける / CHANGELOG.md を置くかは判断
- ~~**ROADMAP.md の肥大化**~~ → v0.20 Phase 93
- ⬜ **CI の穴**（工数: 中）
  - うち、Windows・macOS のテストは v0.20 Phase 87、fuzz の定期実行と対象の拡大は v0.20 Phase 92
    へ移した。残るのは docs-links.yml の定期実行が 60 日で止まる件
  - テストは Linux だけ（`ci.yml` の `runs-on` は ubuntu-latest のみ）。配布している
    macOS・Windows のバイナリは、release.yml で `--version` を確かめるだけ。Windows での
    パスの正規化やリンク検査の不具合の有無は**未確認**
  - fuzz は手動起動のみで、対象は kabosu だけ。実行履歴は 09-06 の 2 回。Phase 77 の
    tankan の 2 件は、コーパスを変異させる簡単なハーネスで 90 秒以内に見つかった
  - ~~`ci.yml` の test / build に `--locked` が無い~~ → v0.19 Phase 82
  - 公開リポジトリの定期実行（docs-links.yml）は、60 日間動きが無いと GitHub が止める
  - 対処案: windows / macos の `cargo test` を matrix に / tankan の `render_svg` を
    fuzz 対象に足し、月次の定期実行
- ⬜ **macOS バイナリが未署名・未公証**（工数: 説明だけなら小・署名するなら中）
  - ブラウザでダウンロードすると Gatekeeper に止められる可能性がある（**未確認**）。
    docs に回避方法の説明が無い
- ⬜ **外部への露出が無い**（工数: 中）
  - repo の description・topics・homepage が空、Discussions 無効、star 0・fork 0
    （`gh repo view` で確認）。README・docs・ライブラリの README が日本語のみ。
    mdBook / VitePress / MkDocs 等との比較が無い。インストールは手動配置か
    `cargo install --git` だけ（Homebrew・cargo-binstall のメタデータ・install
    スクリプトが無い）
  - 対処案: 想定する利用者（例「日本語で設計書を書くチーム」）と他ツールとの比較を
    1 ページに / 英語の README を最低限 / topics・description / cargo-binstall の
    メタデータ。品質側の指摘（上の「配布物」「利用者の体験」）を先に片付けてから
- ⬜ **外部からの貢献の受け口が無い**（工数: 小）
  - CONTRIBUTING・CODE_OF_CONDUCT・issue / PR テンプレートが無く、ラベルも既定のまま。
    貢献を受けるかどうかの表明が無い
- ~~**`.claude/settings.local.json` が .gitignore に入っていない**~~ → v0.19 Phase 82

#### 急がないコード整理

- ⬜ **長い関数**（工数: 中）
  - `crates/yuzu-render/src/pipeline.rs:88` の `render_site`（約 335 行）/
    `crates/tankan/src/sequence/layout.rs` のレイアウト関数（約 430 行）/
    `crates/yuzu-index/src/builder.rs` のビルド関数（約 220 行）/
    `crates/yuzu-core/src/suppress.rs` の抑制の適用（約 220 行）。
    `crates/yuzu-core/src/markdown/mod.rs` は 1094 行
  - 対処案: `render_site` はページ単位の処理と集約を別関数に。`markdown/mod.rs` を
    分けるなら、「comrak を触るのは mod.rs だけ」の規則をディレクトリ単位に
    定義し直す必要がある
- ⬜ **同じ処理が 2 か所にある**（工数: 小）
  - `escape_html` が `yuzu-core/src/markdown/mod.rs:22` と
    `yuzu-render/src/highlight.rs:438` に同じ中身で 2 つ
  - mermaid / math の言語の集合は `yuzu-core/src/lib.rs:143` の
    `is_special_render_lang` と `yuzu-render/src/highlight.rs:324-333` の分岐を
    コメントで同期させているだけ（openapi / jsonschema は `SPEC_LANGS` とテストで縛って
    いるのと非対称）
  - 対処案: `escape_html` を core に 1 つ / 言語を enum にして網羅 match で縛る
- ~~**依存とビルド設定**~~ → sha2 の 2 版と yuzu-index の build.rs は 10-14 に解消を確認。axum の features は v0.20 Phase 93
- ⬜ **性能の気になる点**（工数: 小〜中。**どちらも未計測**）
  - `yuzu-render/src/context.rs` がページごとに nav 全体の URL を作り直している
  - `yuzu-cli/src/commands/build.rs` の git 連携メタが、watch の再ビルドのたびに全履歴を
    `git log` している

### 10-07 見直し

**概要**: 10-07 に、10-04 と同じ 3 つの視点（上級プログラマー・上級マネージャー・
一般利用者）でもう一度全体を見直した結果。10-04 の持ち越し・v0.19 の計画・候補に
すでにある項目は除き、新しい指摘は 42 件（2 件は別々の視点から独立に挙がった）。
3 者は次の 3 点で一致した。

1. 想定する利用者は社内の設計書を書く人なのに、公開してはいけないものが外へ出る経路が
   3 つある（A1〜A3）。v0.19 の他の Phase より先に扱う → 新しい Phase 83
2. 同梱の mermaid・KaTeX の脆弱性の修正は、v0.19 を待たずにパッチで出す → v0.18.1
3. 利用者からの声が届く導線が無い。Release の各アセットのダウンロード数は 1 回で、
   これは release.yml 自身が SHA256SUMS を作るために取得した分。issue は 0 件
   → FAQ と Issues への導線は v0.19 Phase 84、利用者を増やす取り組みは v0.20 の候補

優先順位は 3 者で違った。プログラマーは黙って誤った結果を出す不具合（B1〜B3）、
マネージャーは計画の範囲と完了条件（F4）と、雛形 deploy.yml・docs の先行公開、
利用者は公開範囲・deploy のコンパイル待ち・検索の順位・FAQ を先に挙げた。
工数の小さい不具合は v0.18.1、公開範囲は新しい Phase、deploy.yml と FAQ は docs の
Phase、検索の順位は既知の「2 文字の語」とあわせて v0.20 の候補に置いた。

各項目は 10-04 節と同じく「現状（根拠）・対処案・工数」の順に書く。確認の仕方は
3 段階で書き分ける: 手元で確かめたもの（**10-07 に確認**）、コードで経路を追って
断定したもの（**実機未確認**）、確かめていないもの（**未確認**）。ファイルの行番号は
10-07 時点。v0.18.1・v0.19 へ移した項目は取り消し線にして移動先を書き、詳細は移動先に
書いた（v0.18.1 の分はリリース後、「これまでのリリース」の「完了済み: v0.18」へ、v0.19 の分は
「完了済み: v0.19」へ移した）。
v0.20 で扱う項目も同じく取り消し線にして移動先の Phase を書き、詳細は 10-14 に
確かめ直して各 Phase 節へ移した。

#### A. 公開範囲・情報の出し過ぎ

- ~~**A1 案内が GitHub Pages だけで、公開範囲の注意も社内での置き方も無い**~~ → v0.19 Phase 83
- ~~**A2 原稿の `.md` が frontmatter・HTML コメントごと必ず配信され、止める設定が無い**~~
  → v0.19 Phase 83
- ~~**A3 dev / preview サーバが Host / Origin を検査しない**~~ → v0.19 Phase 83
- ~~**A4 通常の build でも `__yuzu/build_id`（ビルド時刻）が dist に出る**~~ → v0.18.1 で修正済み

#### B. 黙って誤った結果を出す不具合

- ~~**B1 サイト通し番号の本文キャッシュが、他ページの順序の変更で無効化されない**~~ → v0.18.1 で修正済み
- ~~**B2 プロジェクトの祖先に隠しディレクトリがあると、dev が黙って再ビルドしない**~~ → v0.18.1 で修正済み
- ~~**B3 大文字小文字を区別しない FS で、孤児掃除が書いたばかりの出力を消す**~~ → v0.19 Phase 85
- ~~**B4 同伴アセットの存在判定が check と build で食い違う**~~ → v0.19 Phase 85
- ~~**B5 watch 中に辞書ファイルの中身だけを変えると、索引とブラウザのトークナイザがずれる**~~ → v0.20 Phase 89
- ~~**B6 `yuzu fmt` / `lint --fix` が原稿を直接上書きする**~~ → v0.19 Phase 85
- ~~**B7 外部リンク検査の curl が `~/.curlrc` を読む**~~ → v0.18.1 で修正済み
- ~~**B8 用語集の合成で、用語を Markdown として解釈する**~~ → v0.20 Phase 91

#### C. 配布物と依存

- ~~**C1 mermaid.min.js に DOMPurify など他の OSS のライセンスが入っている**~~ → v0.19 Phase 81
- ~~**C2 tankan の crate に corpus が入り、出所の記録が無い**~~ → v0.19 Phase 81
- ~~**C3 dependabot が、追随作業の要る依存（wasm-bindgen・comrak 系）の PR を積む**~~
  → v0.19 Phase 82 の判断点
- ~~**C4 雛形 deploy.yml が毎回 yuzu をソースからコンパイルする**~~（プログラマー以外の
  2 者が独立に指摘）→ v0.19 Phase 84

#### D. 初めての利用者の体験

- ~~**D1 FAQ・トラブルシューティング・問い合わせ先が無い**~~（2 者が独立に指摘）
  → v0.19 Phase 84
- ~~**D2 docs で「設定」と検索しても設定のページが上位に出ない**~~ → v0.20 Phase 89
- ~~**D3 `yuzu check` は整形差分を必ず error にし、外せない**~~ → v0.19 Phase 85 の判断点
- ~~**D4 公開 docs が main から作られ、配布しているバイナリより先に進む**~~
  → v0.19 Phase 84 の判断点
- ~~**D5 docs の目次で、インストール・見た目の設定が見つけにくい**~~ → v0.19 Phase 84
- ~~**D6 他ツールから来た人がつまずく違いが、どこにもまとまっていない**~~ → v0.20 Phase 91（手動のナビ・ナビから隠す機能は含めない）
- ~~**D7 図の client / ssr の選び方が無く、日本語の図種名で検索できない**~~ → v0.19 Phase 84
- ~~**D8 favicon・フッター・ヘッダーのリンクを設定で足せない**~~ → v0.20 Phase 90
- ~~**D9 利用者向けのガイドに内部の言葉が多い**~~ → v0.19 Phase 84
- ~~**D10 読者側の UI の小さな穴**~~ → v0.20 Phase 90
- ~~**D11 読者に見える文言が開発者向け**~~ → v0.20 Phase 90
- ~~**D12 表示とヘルプの小さな誤り**~~ → v0.19 Phase 84

#### E. 公開 crate・テスト・コード

- ⬜ **E1 公開 crate（tankan / mikan）の semver 上の危うさ**（工数: 小〜中）
  - tankan の `Error`（`tankan/src/error.rs`）・`Options` / `Theme` に `#[non_exhaustive]`
    が無い（`DiagramKind` には有る）。mikan の `FormatError` は `#[from] serde_json::Error` /
    `fst::Error`（`mikan/src/error.rs:5,13`）で、serde_json と fst が公開依存になる。
    mikan の `BuildOptions` 等は pub フィールドだけの構造体で、フィールドを足すたびに
    Rust の API として破壊的変更になる（CLAUDE.md の「フォーマットは `serde(default)` で
    足す」とは別の話）。publish-crate スキルに `cargo semver-checks` が無い
  - 対処案: `#[non_exhaustive]` ＋ `Default` かビルダー・エラーの中身を隠す・
    スキルに semver-checks
- ~~**E2 mikan の `Shard::parse` が不正なバイト列で panic・巨大確保をしうる**~~ → v0.20 Phase 92
- ⬜ **E3 大事な経路のテストが無い**（工数: 中。既知「CI の穴」の新しい側面）
  - envKey / routesKey / `build_once` にテストが無い（routesKey は v0.18.1 の B1 で
    テストを足した）。ci.yml の e2e に「編集すると再ビルドが起きる」・dev / preview の
    HTTP 取得・`lint --fix`・`--drafts` が無い。tankan の corpus テストの検証は座標だけで、
    「元の文のラベルが SVG にあるか」を見ていない
  - 対処案: e2e に正方向の watch を 1 本・tankan にラベルの存在の検証
- ⬜ **E4 rel を `/` 区切りにする変換が `rel_to_slash` の外に 8 か所ある**
  （工数: 小。既知「同じ処理が 2 か所にある」の新しい側面）
  - `urlpath::rel_to_slash`（`yuzu-core/src/urlpath.rs:117`）を使わない手書きが
    lib.rs・cache.rs・pipeline.rs・assets.rs・build.rs・fmt.rs・diag.rs にある。メタと本文の
    キャッシュキーが別実装なのに一致が前提。routesKey は `p.rel.display()`（OS 依存）
  - 対処案: `rel_to_slash` にまとめる
- ⬜ **E5 静的ファイルを毎回全バイト読み、ページの sha256 を 1 ページ 4 回計算する**
  （工数: 小。既知「性能の気になる点」の新しい側面。**未計測**）
  - 対処案: サイズと mtime が同じなら読まない・ハッシュは `Page` に 1 回だけ持たせる
- ⬜ **E6 ブラウザ側に自動の検証が無い**（工数: 中）
  - テーマの JS は 13 ファイル・1,041 行。JS のテストも CI でのブラウザ実行も無く、
    v0.18 の Phase 78・79 の確認は人手（Phase 80）だった
  - 対処案: `docs/dist` に対するスモークテスト（検索・テーマ切替・キーボード操作）を
    5〜10 本。Node は CI のジョブの中だけで使う

#### F. 運営と持続性

- ~~**F1 外部の利用者が実測でほぼ 0 で、測る運用も無い**~~ → v0.21 以降の候補
- ⬜ **F2 判断点が応答の無いまま推奨案で出荷されている**（工数: 小。**10-07 に確認**）
  - PR #22（panic の出力・回帰テストの方法・`base_url`）と PR #25（パーマリンクの形・
    読了時間を既定で出すか）は、確認に応答が無かったので推奨案で進めたと PR 本文に
    ある。`base_url` は策定時の案（設定エラー）と違う結論になった。v0.19 の判断点は
    16 件ある
  - 対処案（提案。採否はユーザが決める）: 判断点を「承認済み」と「仮決め」に分けて
    PR と ROADMAP に記録し、仮決めが残るならリリースノートに書く規則を CLAUDE.md に足す
- ⬜ **F3 レビューの記録が GitHub に残らない**（工数: 小）
  - 28 の PR すべてで GitHub 上の reviews・comments が 0 件。PR 本文と ROADMAP には
    「レビュー指摘」が出てくるので、別の経路でレビューしていると考えられるが、誰が
    どの観点で見たかは残っていない
  - release スキルはバンプコミットと ROADMAP の整理を main へ直接 push する手順なので、
    既知の「main の保護（必須チェック）」をそのまま入れると衝突する
  - `.claude/settings.local.json` が `Bash(gh pr *)` を許可しており、`gh pr merge` も含む
  - 対処案: レビューの手順と記録の残し方をスキルにする・release のバンプを PR 経由に
    してから main を保護する
- ~~**F4 v0.19 の計画にリリース判定・ユーザの作業・後回しにできる印が無い**~~
  → v0.19 の方針に追加済み（リリース後は「完了済み: v0.19」に要約）
- ⬜ **F5 性能と、リリース後の不具合件数の推移を測っていない**（工数: 小〜中）
  - ベンチマークが無く、「保存から約 1 秒」（README・docs）を続けて測っていない。
    リリース後に見つかった不具合は ROADMAP の文章の中にしか無い。最後の PR のマージ
    当日にタグを打つ（v0.9.1・v0.10.1 のようなすぐ後のパッチが出やすい）
  - 対処案: 決まった入力の build 時間を CI で測ってリリース行に記録・リリース行に
    「リリース後に見つかった不具合 N 件」・マージからタグまで 1 日空ける
- ⬜ **F6 文書と CI のゲートを二重・三重に管理している**（工数: 小〜中）
  - ci.yml の `grep -q` は 136 個で、verify スキルに 53 個を手で写している。
    `docs/yuzu.toml` の「25-45 行目」が CLAUDE.md・スキル・docs・ci.yml の 5 ファイルに
    直書きされている。release スキルの「過去 11 回」「過去 11 タグ」は古い（v0.18.0 で
    21 リリース目）
  - CLAUDE.md は約 420 行で、セッションのたびに読み込まれる。公開 docs の開発者向け
    ページより詳しく、人が読む順番がどこにも無い
  - 対処案: docs のゲートを `scripts/docs-gates.sh` にまとめて CI とスキルから呼ぶ・
    数値や行番号を「何を見れば分かるか」に書き換える。スキルの JSON 風表記は
    v0.19 Phase 84 の否定 grep で直す
- ~~**F7 名前「yuzu」が他のプロジェクトと重なる**~~ → v0.21 以降の候補
- ⬜ **F8 docs の URL が独自ドメインと org 側のリポジトリに依存し、雛形に焼き込まれて
  いる**（工数: 小。ドメインの管理は**未確認**）
  - `ai.implementer.net` は org の `ai-implementer.github.io` リポジトリの CNAME で
    決まる（10-07 に確認）。雛形の `yuzu.toml:2` と `getting-started.md:433` に URL が
    あり、利用者のプロジェクトにコピーされる。ドメインの保有者と更新期限の記録が無い
  - 対処案: ドメインの保有者と更新日を運用メモに残す・URL を変えるときの
    リダイレクトの方針を決めておく

### 10-12 レビュー

**概要**: v0.19.0 のリリース後（10-12）に、Rust の実装をメンテナンスのしやすさの観点で
見直した結果。上級プログラマーの 3 つの人格（関数の長さを見る「分割派」・1 つの変更で触る
場所を数える「変更コスト派」・不正な状態を型で書けなくしたい「型で語る派」）が並行して読み、
2 巡目で互いの指摘に同意・反論した。既知の「急がないコード整理」と 10-07 見直しの E は除いた。

関数の長さは大きな問題ではなかった（yuzu 本体の関数は平均 20 行台。100 行を超えるのは既知の
4 本のほかに 6 本）。3 者が一致したのは、**同じ判断が 2〜3 か所に別々に書かれていて、手で
揃えている**箇所で、そこから実際の不具合が出ていた。最優先の 3 件（R1〜R3）はどれも手元で
再現した。

確認の仕方は 10-07 節と同じ 3 段階（**10-12 に確認** / **実機未確認** / **未確認**）。
ファイルの行番号は 10-12 時点。
v0.20 で扱う項目は取り消し線にして移動先の Phase を書き、詳細は各 Phase 節へ移した。

#### A. 不具合を再現したもの（3 者が一致した最優先）

3 件とも v0.19.1 で直した。現状・再現手順・直し方は「これまでのリリース」の
「完了済み: v0.19」の v0.19.1 の段落に書いた。

- ~~**R1 dist に何を出すかの判断が 3 か所にあり、食い違っている**~~ → v0.19.1 で修正済み
- ~~**R2 build と check で、検査の一覧と抑制の解釈が別々**~~ → v0.19.1 で修正済み
- ~~**R3 設定値と CLI の引数を入口で検証していない**~~ → v0.19.1 で修正済み

#### B. 同じ判断が 2 か所にあるもの（実害の報告は無い）

- ~~**R4 page と 404 のテンプレート文脈を 2 回書いている**~~ → v0.20 Phase 93
- ~~**R5 URL の分類の手順が linkcheck と render に 1 つずつある**~~ → v0.20 Phase 93

#### C. 構造の整理（防げる不具合は少ない）

- ⬜ **R6 render_body_html（292 行）のノード生成と、記法ごとの組み替え**（工数: 中）
  - `NodeHtmlBlock` の生成が 5 か所・`arena.alloc(AstNode::new(..))` が 4 か所、同じ 11 行の
    クロージャを 2 回定義している（`markdown/mod.rs`）。タブ・折りたたみ・用語集は解析側が
    tabs.rs / collapse.rs / glossary.rs にあるのに、組み替えだけが mod.rs にあり、記法の変更が
    2 ファイルにまたがる
  - 対処案（分割派と変更コスト派が合意）: ノード生成を 1 つの関数にまとめ、組み替えを各記法の
    モジュールへ移す。**適用の順序は本体の 1 関数に残す**（タブの判定は展開前・分量は展開後に
    数える・用語集は他の適用の後、の制約が記法をまたぐため）。本体は約 150 行になる見込み
  - あわせて CLAUDE.md の「`markdown/mod.rs` が comrak を触る唯一の場所」を「markdown/ 配下だけ」に
    直す（実際は 6 ファイル。**10-12 に確認**）
- ⬜ **R7 合成ページの `Page.src` は実在しないパスで、除外は否定のフィルタに頼っている**
  （工数: 中。**10-12 に確認**（件数））
  - `!p.is_generated()` / `!page.is_generated()` が 21 か所。書き込みや診断の経路を足すときに
    フィルタを書き忘れてもコンパイルが通る
  - 対処案: `PageOrigin { File(PathBuf), Generated(GeneratedKind) }` にし、ファイルのパスは
    `source_file() -> Option<&Path>` からしか取れなくする
- ⬜ **R8 出力先と原稿への書き込み口を clippy で縛る**（工数: 小。**10-12 に確認**（件数））
  - 「書き込みは `write_under` / `rewrite_source` だけ」はコメントで縛っている。今は守られている
    （テスト以外の `fs::write` / `remove_dir_all` は実装そのものと雛形の 4 か所だけ）
  - 対処案: `clippy.toml` の `disallowed-methods` で禁じ、4 か所だけ許す（前例は `main.rs` の
    `print_stdout`）
- ~~**R9 CACHE_FORMAT_VERSION の上げ忘れをテストで検出する**~~ → v0.20 Phase 93
- ⬜ **R10 小さい整理**（工数: 各小）
  - `build_once` から、テストの無い同義語の合成と丸め（IndexParams の組み立て）を純関数で出す
  - cli の run 関数（check・lint・search・dev・llms）にテストが 0 件。`lint --fix` の収束ループを
    `fmt.rs` のように純関数に出してテストする
  - `yuzu_config::load` の保護対象の配列（`resolve.rs:84-89`）とエラー文言の match が別で、
    `_ =>` が `.yuzu` の文言になっている。文言を配列に入れる
  - tankan: 前置き行（`%%{..}%%`・frontmatter・コメント）を飛ばす処理が 11 か所、SVG のルート要素が
    9 か所にコピーされ、frontmatter の `title:` の扱いが 4 通りに分かれた（引用符を外すのは packet
    だけ）。図種を足すたびにコピーが増える
  - mikan の `make_excerpt`（135 行）の窓を選ぶ処理を出し、総当たりの参照実装と比べるテストを書く
  - `BuildCache::meta(rel, source_hash)` は 2 つの `&str` を取り違えても通る（`SourceHash` 型。
    既知の「sha256 の 4 回計算」と一緒に）。`collect_sections` の `sections.last_mut().unwrap()`
    7 か所は状態の構造体にすれば消える。drafts・force の bool が 7 段そのまま渡る

#### 判断の記録

- **分けなくてよい**: `build_once`（処理の順序がそのまま仕様。分けると状態を引数で運ぶだけ）・
  `yuzu_config::load`（順序に意味のある検証が並ぶ）・`check::run`（並びが「check が何を見るか」の
  一覧として読める）・表を引くだけの関数（`syntax_message`・`is_css_color_name`）
- **型にしなくてよい**: `RenderCtx` / `IndexCtx` の Option 3 つ（組み合わせはどれも有効）・
  mikan の検索の呼び出し順の typestate（JS と wasm の境界で型が消え、未ロードでも結果が減るだけ）・
  `base_url` の型（読む場所が 10 か所ほどあり、得られるのは R3 の構造体で足りる）
- **良くできている点**: `markdown_options` と分割代入テスト・設定の `table_codec!`（フィールドを
  足すとコンパイルエラーかテストで止まる）/ `GeneratedKind` の網羅 match と rules.rs の const fn /
  `Cx`（生成を 1 か所に限定）と `PageCodeRenderer`（並列ループで共有するとコンパイルエラー）/
  `apispec/render.rs` は 1900 行のファイルでも最長 59 行、`fmt.rs` は純関数とテスト 8 本

