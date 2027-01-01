# ロードマップ

setoka の開発計画（今の版の Phase・候補）と、これまでの版の 1 行の要約。**このファイルが Phase 状態の正**
（README には現在の版と概要だけを置く）。リリース済みの版の内訳と、レビュー・見直しの記録（中身と
判断の経緯）は [ROADMAP-history.md](ROADMAP-history.md)。レビュー・見直しの未着手の項目は、下の
「レビューからの持ち越し（未着手）」で状態を管理する。

## 現在: v0.24 まで公開済み

crates.io で公開済みなのは kabosu 0.2.1 / tankan 0.2.3 / mikan 0.4.0 / shikuwasa・amanatsu・jabara 0.2.0 / hebesu・kunenbo 0.1.0。
v0.24 で版を上げた tankan 0.2.4・amanatsu 0.3.0・mikan 0.4.1・kunenbo 0.1.1 と、新しい hebesu-cli 0.1.0 の公開はまだ（setoka の
リリースとは非同期。kunenbo を hebesu-cli より先に公開する。手順は `publish-crate` スキル）。v0.24 の計画と各 Phase の記録は
ROADMAP-history.md の「完了済み: v0.24（Phase 116〜121）の内訳」。

次の **v0.25** は未策定。候補は下の「今後の候補」。v0.24 の計画で v0.25 の候補に回したのは、ci.yml のシェルの e2e を Windows でも
動かすこと・CI の穴・長い関数・walkdir 3 系への更新。mermaid 13 系への更新も候補に入っている。

### 解除の条件（持ち越している固定と除外）

- **comrak の `=1.2.0`**: 上流の新しい版で、Phase 120 の整形のコーパステスト（冪等と HTML の同一）と、setoka-core の
  `format_test` の日本語の強調・脚注のラベル・複数行の数式・情報文字列のテストが通ったら上げる
  - 12-31 に確かめた結果（121）: 1.5.0（12-28）も満たしていない。日本語の強調の前後の文字を数値文字参照に変える。Phase 120 で
    「壊れる整形はせずに原稿のまま返す」ようにしたため、日本語の強調のテストが 1.5.0 でも通ってしまっていたので、整形を見送ったら
    落ちるように直した
- **DOMPurify の勧告 2 件の除外**（`scripts/vendor-advisories.sh`）: mermaid が DOMPurify 3.4.18 以降を中に入れた版を出したら
  mermaid を上げて外す。**deps.yml の週次の実行では気付けない**（今同梱している版を勧告と照合するだけで、mermaid の新しい版は
  見ない）ので、`cargo update` の時などに手で確かめる: `npm view mermaid versions` で新しい版を見て、その版の tarball の
  `dist/mermaid.min.js.map` の `sources` から `dompurify@` の版を読む（無ければ `dist/mermaid.min.js` を調べる）。`package.json` の
  範囲（`^3.4.17` など）では、中に入っている版は分からない
  - 12-30 に確かめた結果: 12 系の最新は 12.4.1 のまま（DOMPurify 3.4.17）で、条件は満たしていない。13.0.0（12-16）は DOMPurify を
    含まないが、全体を書き直した版で source map も無い。上げるかは別に決める（下の「今後の候補」の「mermaid 13 系への更新」）
- **es-toolkit と js-yaml の勧告の除外**（同じスクリプト。12-30 の PR #153 と 12-31 の PR #159）: mermaid が es-toolkit 1.53.1 以降・
  js-yaml 4.3.3 以降を中に入れた版を出したら上げて外す。確かめ方は DOMPurify と同じ。es-toolkit は問題の関数が入って
  いないので影響しないが、js-yaml は細工した図で起きる（起こせるのは信頼する前提の書き手だけなので受け入れている）

## 今後の候補

### dogfooding 候補（v0.13 Phase 61 からの持ち越し）

- ~~**OS ダーク追従** / **見出しパーマリンクのキーボード到達性** / **`<head>` メタ** /
  **ページメタの拡充（読了時間・文字数）**~~ — 4 件とも v0.18 の Phase 76・78・79 で
  実装済み（内訳は「これまでのリリース」の「完了済み: v0.18」）

### 10-07 見直しからの候補

- ~~**最初の外部利用者**（10-07 見直しの F1）~~ → v0.21 Phase 99（記録の手順と基準値）。露出は
  Phase 94〜98、観察は v0.21 のリリース後。外部の利用者を得て、その使い方を観察する
  - 現状（10-07 に確認）: Release の各アセットのダウンロード数は v0.16〜v0.18 で 1 回
    ずつで、これは release.yml の publish-release が SHA256SUMS を作るために
    `gh release download` した分。直近 14 日の閲覧は約 80 回・閲覧者 1 人、issue は
    累計 0 件（`gh api`）
  - 対処案: リリースごとに、自分の取得分を引いたダウンロード数と閲覧数をリリース行に
    記録する。FAQ と Issues への導線（v0.19 Phase 84）の後に、既知の「外部への露出」
    （英語の README・他ツールとの比較・cargo-binstall）とあわせて進める
- ~~**検索の順位**（10-07 見直しの D2）~~ → v0.20 Phase 89
- ~~**名前「yuzu」の調査**（10-07 見直しの F7）~~ → v0.21 Phase 94（11-15 にユーザが setoka へ
  変えると決めた）
  - 現状: GitHub でリポジトリ名に yuzu を含むものは約 2,850 件で、上位は Switch
    エミュレータの関連。crates.io の名前が取られている件は既知。商標は**未調査**
  - 対処案: 改名するか、区別のための副名を付けるかを早めに決める（URL・雛形・crate 名が
    増えるほど改名の費用が上がる）。商標を簡単に調べる
  - 調査は v0.20 の期間中にユーザが進める（v0.20 のユーザの作業。v0.21 の外部への露出の前提）

### PR #53 のレビューからの候補（10-14）

PR #53 のレビュアー側の協議で提案され、こちらの 3 人格の協議（v0.20 の方針を参照）でも
「需要はまだ仮説で、今ある機能と docs でおおむね足りる」と見た。どれも、最初の外部利用者の
導入を観察してから（上の「最初の外部利用者」）着手するかを判断する。v0.20 の Phase 91 には、
導入で実際に止まる所の修正と docs だけを入れた。再レビューは「非破壊 init → PR 検証 CI の生成 →
詳細な JSON」の順を提案したが、順序は観察で多かった止まり方から決める（3 人格とも、順序を先に
決めずに前提だけを書く意見）。前提は、init は `input.dir = "."` の扱い、JSON は互換性の方針
（v0.21 Phase 95）。v0.21 のリリース後に観察してから判断する。

- **既存 Markdown 向けの非破壊 `init`** — 原稿のディレクトリを指定し、最小の setoka.toml だけを
  作る（既存の設定があれば止まる。原稿の移動・変換・公開はしない）
  - 今あるもの: 手順は `guide/install.md` の「既存のフォルダで始める」にあり、空の setoka.toml に
    `input.dir` を書けば build できる（10-14 に確認）。自動にできるのは手順の最初の 2 つだけで、
    deploy.yml は渡らない。リポジトリ直下の原稿は `input.dir = "."` が設定エラーなので救えない
  - 戻せない決定: サブコマンドの名前と引数。直下の原稿を扱うなら、先に `input.dir = "."` の
    扱い（dist・.setoka・public・theme・README 類を走査から外す設計）を決める必要がある
- **公開物の詳細な JSON**（出力ファイルと、どの原稿・設定から出たか）— 人向けの 1 行の要約は
  v0.20 Phase 91 に入れた。JSON は `check --format json` と並ぶ戻せない契約になり、出力ごとの
  由来は出力マニフェスト（`setoka-core/src/output.rs`）に無いので新しく記録する必要がある。
  互換性の方針の後（v0.21 Phase 95 で `--format json` のキーは消さない約束にしたので、足す JSON もこの約束の対象になる）
- **PR 検証 CI の雛形の生成** — docs の例は v0.20 Phase 91 に入れた。`setoka new` で生成するのは、
  既存の workflow を上書きしない作りと明示の選択が要るので、観察の後

### その他の候補

- **walkdir 3 系への更新**（v0.25 の候補。v0.24 の計画で回した（12-27 に確定）。12-13 に dependabot の #138 を閉じて決めた）— walkdir 3.0.0（12-07）は作り直しの版で、
  ファイルの確認から使用までの間にディレクトリがリンクに差し替えられる問題（TOCTOU）への対策として、親ディレクトリの記述子からの
  相対で開くように書き直し、メタデータの型も std のものから walkdir 独自の型に変わった。setoka は原稿の走査（シンボリックリンクの
  区別を含む。`markdown_census`）・静的ファイルの走査（setoka-render の `assets.rs`）・kunenbo の孤児掃除（`orphans.rs`）に使うので、
  動作を確かめてから上げる。notify・rust-embed・syntect が walkdir 2 のままなので 2 と 3 が両方入る。kunenbo（公開済み）の版も決める。`dependabot.yml` で 3 以降を止めている
- ~~**hebesu を単独のコマンドとして出す**~~ → v0.24 Phase 119（12-31）（v0.22 Phase 104 で延期を決め、v0.23 の計画で v0.24 へ移した。11-30 に確定）— Markdown（や素のテキスト）を
  読んで表記ゆれを報告・自動修正する CLI。Markdown を読むなら comrak に依存し、コードブロック・URL を除く決めごと
  （setoka-core の `extract_text_spans` と同じにするか）と、用語辞書の書き方（設定ファイル）を決める
- ~~**API 仕様の検査（`setoka check` / amanatsu の `check`）で文書の中の参照も見る**~~ → v0.24 Phase 118（12-31）（v0.22 Phase 103 のレビューで
  分かった）— 今は別ファイルへの `$ref` の読み込みとパースまでで、`#/components/schemas/Nope` のように指す先が無い
  参照や循環は、描画で注記になるだけで check は何も言わない。足すと check の出力が増える（新しい診断）。参照ファイルの
  上限に読めなかったファイルも数えるか（今は読めたファイルだけ）も一緒に決める
- ~~**mikan も書き込みの口の縛りに入れる**~~ → v0.23 Phase 114（12-13。`lib.rs` に属性を足し、`crates/mikan/clippy.toml` を消した）（v0.22 Phase 106 で決めた）— 今は
  `crates/mikan/clippy.toml` でワークスペースの `clippy.toml` の縛り（R8）を外している。vaporetto 0.7 への更新か mikan の版上げで
  wasm を作り直すときに、mikan の `lib.rs` に `#![cfg_attr(test, allow(clippy::disallowed_methods))]` を足して
  `crates/mikan/clippy.toml` を消す（src を変えるので wasm の作り直しと同じ PR にする）。mikan の publish より前に行う
- **ci.yml のシェルの e2e を Windows でも動かす**（v0.25 の候補。v0.24 の計画で回した（12-27 に確定）。v0.22 Phase 101 で延期を決め、v0.23 の計画で v0.24 へ移した。11-30 に確定）— 今の
  Windows・macOS の CLI の確認は setoka-cli の結合テスト（`crates/setoka-cli/tests/`）だけで、ci.yml の e2e（bash。
  Linux だけ）が見ている build の報告・リンクの遮断・外部リンク検査などは Windows で動かしていない。パスと改行の
  違いで直す所が多い
  - あわせて、e2e を docs ゲート（`scripts/docs-gates.sh`）と同じくスクリプトにして、ci.yml と verify スキルから呼ぶか
    決める（v0.22 Phase 107 で延期した。verify スキルの 6 節は今も ci.yml の e2e の一部を手で写している）
- ~~**client 描画の Mermaid の書き間違いを check で報告する**~~ → v0.24 Phase 117（12-30。`mermaid-syntax`）（v0.23 の計画で v0.24 へ移した（11-30 に確定）。setoka-core は tankan に依存できないので、検査は setoka-render 側に置き `rules::CHECK_ONLY` に足す。mermaid の版の判断（v0.23 Phase 115）の後）（v0.19 Phase 85 から移した）— 今は
  既定の client では build も check も何も言わない。tankan のパースだけ通し、未対応
  （`is_unsupported`）以外の構文エラーを抑制できる warning で報告する案。tankan が未対応の
  書き方を誤りとして報告しないよう、切り分け方を決めてから扱う
- ~~**mermaid 12 系への更新**~~ → v0.23 Phase 115（12-13。12.4.1 の通常版で、11 の見た目を保った） — v0.18.1 で 11 系に留めた（12.x は tankan の互換対象の版と
  あわせて決める）。Phase 82 の照合で、11 系の最新の 11.17.2 が束ねる DOMPurify・js-yaml・
  KaTeX に勧告が 5 件見つかり、影響しない理由を書いて `scripts/vendor-advisories.sh` で
  除外している（10-10）。11-06 に DOMPurify の 3 件（修正は 3.4.17）、12-06 に DOMPurify の 2 件（修正は 3.4.18・3.5.0。
  SAFE_FOR_TEMPLATES の不具合で、mermaid は渡していない）を同じく除外に足した（計 10 件）。
  12 系へ上げるときに除外を外して照合し直す
  - 11-17 に確かめたこと: 12.0.0（2026-09-10）は非互換の版で、レイアウトの既定が ELK になり
    （`mermaid.min.js` が gzip 後で約 500 kB 増える）、既定の見た目が変わる（`layout: dagre`・`look: classic` で
    前の見た目を保てる）。必要なブラウザは Safari 17.4 以降。最新の 12.3.0 の依存は DOMPurify ^3.4.17・
    KaTeX ^0.18.0 で、js-yaml は外れた（11-17 の時点の除外 8 件は外せる見込み。12-06 に足した 2 件は 3.4.18 以降で直るので、12 に入っている DOMPurify の版を確かめる）。同梱の elkjs 0.12.1 は「EPL-2.0 OR
    GPL-3.0-or-later」。ELK を含まない tiny 版（`@mermaid-js/tiny`）は mindmap・architecture・KaTeX・
    遅延読み込みに対応しない。判断点は「12 の通常版 / tiny 版 / 11 のまま」と、見た目を tankan の SSR の図と
    そろえるか
- **mermaid 13 系への更新**（v0.25 の候補。12-30 に見つけた）— 13.0.0（12-16）は全体を書き直した版。12-30 に tarball を見て確かめたこと:
  `mermaid.min.js` は約 5.8 MB から約 2.7 MB に減り、DOMPurify を含まない（勧告の除外 2 件は不要になる）。source map が無いので、
  中のパッケージとライセンス文を source map から集める `scripts/vendor-mermaid.sh` はそのままでは使えない。見た目・設定
  （`mermaid-init.js`）・必要なブラウザの違いは調べていない
- ~~**vaporetto 0.7 系への更新**~~ → v0.23 Phase 114（12-13。分かち書きは変わらなかった）（vaporetto に依存しモデルを同梱しているのは公開している mikan なので、mikan の版も上がる） — 0.7.0（10-24）はモデルの形式が変わり、同梱のモデル
  （vaporetto-models v0.5.0 の `bccwj-suw_c1.0`。0.6 の形式）を `model version mismatch` で読めない。
  モデルの差し替えと検索 wasm の作り直しが要るので、自動では上げず手動で行う（11-06。dependabot の
  #74・#75 を閉じ、`dependabot.yml` の ignore に足した）
  - wasm を作り直すので、上の「mikan も書き込みの口の縛りに入れる」を同じ PR で行う
  - 0.7 の形式のモデルは vaporetto 本体の v0.7.0 のリリースに添付されている（`bccwj-suw_c1.0.tar.xz` も
    ある）。`scripts/vendor-vaporetto-model.sh` の取得元（今は vaporetto-models）と SHA-256 を差し替える
  - 上流のリリースノートでは、BCCWJ だけのモデルは 0.5.0 のものを `convert_bincode_model` で新しい
    形式へ変換したもの。分かち書きは変わらない見込みだが `setoka search` で確かめ、変わるなら
    `CACHE_FORMAT_VERSION` を上げる
  - vaporetto と vaporetto_rules は同じ版にする（片方だけだと 0.6 と 0.7 が両方入る）
  - 11-17 に確かめたこと: 0.7.0 は MIT OR Apache-2.0 で、MSRV を宣言していない。`bccwj-suw_c1.0` の 0.7 形式の
    モデルがリリースに添付されている。モデルの形式が変わるので、読者のブラウザに古い検索 wasm が残っていると
    新しいモデルを読めず、キャッシュが切れるまで検索が止まる（リリースノートの「非互換と注意」に書く）
- ~~**CLI の e2e を Windows でも実行する**~~ → v0.22 Phase 101（延期可）（v0.20 Phase 87 から移した）— Windows・macOS は
  `cargo test` だけで、ci.yml の e2e（`setoka new` → build → check）は ubuntu だけ
- **i18n** — テーマ UI 文字列の多言語化（v0.21 の対象の読者は当面日本語だけ。英語に変える可能性は
  ある = 11-15 にユーザが決めた。Phase 98）
  - Admonition のラベル（NOTE・TIP 等の見出しの文言）もここで扱う（v0.20 Phase 90 から移した）
  - 規模（実測）: jinja 18 ＋ テーマ JS 19 ＋ apispec 35 ＋ crossref 3 文字列。
    `site.lang` は `<html lang>` の 2 箇所でしか使われていない
  - 半端になる懸念: **検索（vaporetto の分かち書き）と `lint.rules`（全角英数・
    半角カナ・長音符）は日本語固有**なので、UI だけ多言語化しても中途半端
  - 代替にならない: テーマ上書き（`theme/templates/`）で文言は今でも変えられるが、
    粒度がファイル単位でアップストリームから fork することになる
    （`search-ui.js` は 470 行）
  - 最小案: `theme.strings` の部分上書き辞書（`theme.css_vars` / `glossary.terms` と
    同型）。既定を日本語のまま据え置けばスナップショットは動かない
  - 線引きが要る: apispec の文言は**描画のエラーボックスと `setoka check` の診断で共有**
    しているので、翻訳すると `--format json` の出力も言語で変わる
- **ドキュメントバージョニング** — 要否含め保留中
- **VS Code 拡張** — wasm プレビュー
  - 前提: `setoka-core` / `setoka-render` が 9 ファイルで `std::fs` に依存しており
    I/O 抽象化が要る
- **setoka 本体の crates.io 公開** — 汎用ライブラリ層は tankan・mikan まで公開済み
  - 障害: 名前 `yuzu`・`yuzu-core` が別プロジェクトに取得済み
  - 単一パッケージ化するか名称を再検討する必要がある（Phase 37 の決定事項）
  - 11-15: v0.21 Phase 94 で setoka へ改名すると決めた。crates.io の `setoka` は 11-15 の時点で空き。
    名前の問題は無くなるが、7 crate を出すか 1 つにまとめるかは残る（v0.21 では取らないと決めた = 94）

### レビューからの持ち越し（未着手）

レビューと見直しで見つかり、まだ着手していないもの（v0.20 Phase 93 で ROADMAP-history.md の
「レビューと見直しの記録」から写した）。**未着手の項目の状態はここで管理する**（片付けたら ~~取り消し線~~
と行き先を書く）。中身・対処案・判断の経緯は ROADMAP-history.md の同じ見出し。10-12 レビューの 4 つと
v0.10.1 レビューの 1 つは中身ごと、10-04 見直しと 10-07 見直しの分は見出しだけを写した
（10-07 の F1・F7 は上の「10-07 見直しからの候補」）。

- 10-04 見直し
  - ⬜ **権限と知識が 1 人に集中している**（工数: 小。v0.21 は PR を受け付けないので、main の保護と 2 人目の owner は扱わない）
  - ~~**0.x の互換性方針・CHANGELOG・アップグレードガイドが無い**~~ → v0.21 Phase 95
  - ⬜ **CI の穴**（工数: 中）
  - ~~**macOS バイナリが未署名・未公証**~~ → v0.21 Phase 96（説明だけ。署名・公証は判断点）
  - ~~**外部への露出が無い**~~ → v0.21 Phase 96・98（cargo-binstall・README・比較のページ）
  - ~~**外部からの貢献の受け口が無い**~~ → v0.21 Phase 97
  - ⬜ **長い関数**（工数: 中）
  - ~~**同じ処理が 2 か所にある**~~ → v0.23 Phase 108（`escape_html` は v0.22 Phase 103 で setoka-render の写しを消し、
    setoka-core の写しは依存の向きのため残して、amanatsu と同じ結果を返すことをテストで確かめる。mermaid / math の
    言語の集合は `SpecialLang` にし、render は網羅の match で分ける）
  - ⬜ **性能の気になる点**（工数: 小〜中。どちらも未計測）
- 10-07 見直し
  - ⬜ **E1 公開 crate（tankan / mikan）の semver 上の危うさ**（工数: 小〜中）
  - ~~**E3 大事な経路のテストが無い**~~ → v0.22 Phase 101
  - ~~**E4 rel を `/` 区切りにする変換が `rel_to_slash` の外に 8 か所ある**~~ → v0.23 Phase 110（12-06。8 か所とも `rel_to_slash` に替えた）
  - ~~**E5 静的ファイルを毎回全バイト読み、ページの sha256 を 1 ページ 4 回計算する**~~ → v0.24 Phase 116（12-30。sha256 は 1 ページ 1 回にした。静的ファイルの処理は合わせて 3〜4 ms なので直さない）
  - ~~**E6 ブラウザ側に自動の検証が無い**~~ → v0.22 Phase 100
  - ⬜ **F2 判断点が応答の無いまま推奨案で出荷されている**（工数: 小）
  - ⬜ **F3 レビューの記録が GitHub に残らない**（工数: 小）
  - ⬜ **F5 性能と、リリース後の不具合件数の推移を測っていない**（工数: 小〜中）
  - ~~**F6 文書と CI のゲートを二重・三重に管理している**~~ → v0.22 Phase 107（11-23。docs ゲートは `scripts/docs-gates.sh` の 1 か所にし、
    行番号の直書きをやめた。e2e は ci.yml に残した）
  - ⬜ **F8 docs の URL が独自ドメインと org 側のリポジトリに依存し、雛形に焼き込まれている**（工数: 小。v0.21 Phase 94 で URL は `/setoka/` に変えたが、利用者がユーザだけなので保有者・更新日の記録は扱わなかった）
- 10-12 レビュー（R6・R7・R8・R10）と v0.10.1 レビュー（中身ごと写したもの）

- ~~**R6 render_body_html（292 行）のノード生成と、記法ごとの組み替え**~~ → v0.23 Phase 108（工数: 中。11-30。
  `render_body_html` は 125 行になり、組み替えは各記法のモジュールへ移した。ノードは `mod.rs` の 3 つの関数で作る）
  - `NodeHtmlBlock` の生成が 5 か所・`arena.alloc(AstNode::new(..))` が 4 か所、同じ 11 行の
    クロージャを 2 回定義している（`markdown/mod.rs`）。タブ・折りたたみ・用語集は解析側が
    tabs.rs / collapse.rs / glossary.rs にあるのに、組み替えだけが mod.rs にあり、記法の変更が
    2 ファイルにまたがる
  - 対処案（分割派と変更コスト派が合意）: ノード生成を 1 つの関数にまとめ、組み替えを各記法の
    モジュールへ移す。**適用の順序は本体の 1 関数に残す**（タブの判定は展開前・分量は展開後に
    数える・用語集は他の適用の後、の制約が記法をまたぐため）。本体は約 150 行になる見込み
  - あわせて CLAUDE.md の「`markdown/mod.rs` が comrak を触る唯一の場所」を「markdown/ 配下だけ」に
    直す（実際は 6 ファイル。**10-12 に確認**）
- ~~**R7 合成ページの `Page.src` は実在しないパスで、除外は否定のフィルタに頼っている**~~ → v0.23 Phase 109
  （工数: 中。**10-12 に確認**（件数）。12-02。`Page.origin: PageOrigin` にし、原稿のパスは `source_file()` と `source_pages` からだけ取れる）
  - `!p.is_generated()` / `!page.is_generated()` が 21 か所。書き込みや診断の経路を足すときに
    フィルタを書き忘れてもコンパイルが通る
  - 対処案: `PageOrigin { File(PathBuf), Generated(GeneratedKind) }` にし、ファイルのパスは
    `source_file() -> Option<&Path>` からしか取れなくする
- ~~**R8 出力先と原稿への書き込み口を clippy で縛る**~~ → v0.22 Phase 106（工数: 小。**10-12 に確認**（件数）。11-23 にルートの
  `clippy.toml` で縛った。書き込みに加えて削除と作成も禁じ、キャッシュ・setoka-index・setoka-render のディレクトリの作成と削除も
  kunenbo の口に替えた）
  - 「書き込みは `write_under` / `rewrite_source` だけ」はコメントで縛っている。今は守られている
    （テスト以外の `fs::write` / `remove_dir_all` は実装そのものと雛形の 4 か所だけ）
  - 対処案: `clippy.toml` の `disallowed-methods` で禁じ、4 か所だけ許す（前例は `main.rs` の
    `print_stdout`）
- ~~**R10 小さい整理**~~ → v0.22 Phase 101・v0.23 Phase 110・114（12-13 に `make_excerpt` を片付けて完了）（工数: 各小。run 関数のテストと `lint --fix` の収束のループは v0.22 Phase 101、残りは v0.23 Phase 110。mikan の `make_excerpt` は Phase 114。12-06 に setoka の側（build_once・resolve.rs・BuildCache::meta・collect_sections・drafts と force）と tankan（前置き行と SVG のルート要素）を片付けた。残りは `make_excerpt`（Phase 114））
  - `build_once` から、テストの無い同義語の合成と丸め（IndexParams の組み立て）を純関数で出す
  - cli の run 関数（check・lint・search・dev・llms）にテストが 0 件。`lint --fix` の収束ループを
    `fmt.rs` のように純関数に出してテストする
  - `setoka_config::load` の保護対象の配列（`resolve.rs:84-89`）とエラー文言の match が別で、
    `_ =>` が `.setoka` の文言になっている。文言を配列に入れる
  - tankan: 前置き行（`%%{..}%%`・frontmatter・コメント）を飛ばす処理が 11 か所、SVG のルート要素が
    9 か所にコピーされ、frontmatter の `title:` の扱いが 4 通りに分かれた（引用符を外すのは packet
    だけ）。図種を足すたびにコピーが増える
  - mikan の `make_excerpt`（135 行）の窓を選ぶ処理を出し、総当たりの参照実装と比べるテストを書く
  - `BuildCache::meta(rel, source_hash)` は 2 つの `&str` を取り違えても通る（`SourceHash` 型。
    既知の「sha256 の 4 回計算」と一緒に）。`collect_sections` の `sections.last_mut().unwrap()`
    7 か所（11-28 は 6 か所）は状態の構造体にすれば消える。drafts・force の bool が 7 段そのまま渡る
- ⬜ **`.devcontainer/post-create.sh` の Claude Code インストーラ** — 取得した
  `install.sh` を検証せず bash へ渡している
  - 緩和されている点: **インストーラ自身がダウンロードしたバイナリを SHA-256 検証する**
    （バージョンごとの `manifest.json` の値と照合し、不一致なら削除して終了）
  - 残るギャップ: スクリプトの TOFU のみ
  - 固定を見送った理由: `install.sh` に公開チェックサムが無く、ベンダ更新のたびに
    devcontainer のビルドが壊れる
  - 着手するなら: バージョン指定（`bash -s -- <version>`）は可能なのでそこから

## これまでのリリース

各版の要約と Phase ごとの内訳は [ROADMAP-history.md](ROADMAP-history.md)。

- **v0.1**（Phase 1〜6）build / dev サーバ / 日本語検索 / llms.txt / tankan SSR / fmt・lint・check
- **v0.2**（Phase 7〜12）執筆表現 / 数式 / ページナビ / 検索のセクション単位化 / インクリメンタルビルド
- **v0.3**（Phase 13〜18）執筆の改善 / ページ Markdown の配信とコピー / 用語統一 lint
- **v0.4**（Phase 19〜23）表記ゆれの lint / 検索の同義語・誤字 / OpenAPI・JSON Schema の SSR
- **v0.5**（Phase 24〜29）tankan のスタイル構文 / コードブロックの索引
- **v0.6**（Phase 30〜35）検索の位置情報（フォーマット v3）/ フレーズ検索 / 並列化
- **v0.7**（Phase 36〜38）公開・配布の整備
- **v0.8**（Phase 39〜41）執筆機能の拡充
- **v0.9**（Phase 42〜45）執筆機能の拡充 第 2 弾
- **v0.10**（Phase 46〜49）実運用の質を上げる
- **v0.11**（Phase 50〜53）執筆機能の拡充 第 3 弾
- **v0.12**（Phase 54〜57）読む体験の完成
- **v0.13**（Phase 58〜61）lint の制御性
- **v0.14**（Phase 62〜63）設定基盤の刷新 = TOML 化
- **v0.15**（Phase 64〜67）正しさ・堅牢性
- **v0.16**（Phase 68〜71）kabosu の TOML 1.0 完全対応
- **v0.17**（Phase 72〜75）CLI の使い心地
- **v0.18**（Phase 76〜80）公開サイトの仕上げ
- **v0.19**（Phase 81〜86）配布物と第一印象
- **v0.20**（Phase 87〜93）最初の利用者が当たる所を直し、検証の穴を埋める
- **v0.21**（Phase 94〜99）外部への露出（名前を yuzu から setoka へ）
- **v0.22**（Phase 100〜107）単独で使える機能を crate に切り出し、検証の穴を埋める
- **v0.23**（Phase 108〜115）依存の追随とコードの整理
- **v0.24**（Phase 116〜121）執筆の時の検査を広げ、性能を測る
