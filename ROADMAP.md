# ロードマップ

setoka の開発計画（今の版の Phase・候補）と、これまでの版の 1 行の要約。**このファイルが Phase 状態の正**
（README には現在の版と概要だけを置く）。リリース済みの版の内訳と、レビュー・見直しの記録（中身と
判断の経緯）は [ROADMAP-history.md](ROADMAP-history.md)。レビュー・見直しの未着手の項目は、下の
「レビューからの持ち越し（未着手）」で状態を管理する。

## 現在: v0.23（Phase 108〜115）

**v0.22.0 まで公開済み**。kabosu 0.2.1 / tankan 0.2.2 / mikan 0.3.0 と、v0.22 で切り出した shikuwasa / amanatsu / hebesu / jabara /
kunenbo（どれも 0.1.0）は crates.io で公開済み（setoka のリリースとは非同期。手順は `publish-crate` スキル）。v0.22 の計画と
各 Phase の記録は ROADMAP-history.md の「完了済み: v0.22（Phase 100〜107）の内訳」。

次は **v0.23**（テーマ「**依存の追随とコードの整理**」）を 8 つの Phase で進める。11-28 に策定した。v0.22 の策定（11-17）で
依存の追随とコードの整理を v0.23 の予定にしており、11-28 に依存とコードの今の状態を調べて Phase を決めた（下の「現状の確認」）。
テーマと範囲は 11-30 にユーザが確定した（下の「v0.23 の方針」）。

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

- **walkdir 3 系への更新**（v0.24 の候補。12-13 に dependabot の #138 を閉じて決めた）— walkdir 3.0.0（12-07）は作り直しの版で、
  ファイルの確認から使用までの間にディレクトリがリンクに差し替えられる問題（TOCTOU）への対策として、親ディレクトリの記述子からの
  相対で開くように書き直し、メタデータの型も std のものから walkdir 独自の型に変わった。setoka は原稿の走査（シンボリックリンクの
  区別を含む。`markdown_census`）・静的ファイルの走査（setoka-render の `assets.rs`）・kunenbo の孤児掃除（`orphans.rs`）に使うので、
  動作を確かめてから上げる。notify・rust-embed・syntect が walkdir 2 のままなので 2 と 3 が両方入る。kunenbo（公開済み）の版も決める。`dependabot.yml` で 3 以降を止めている
- **hebesu を単独のコマンドとして出す**（v0.24 の候補。v0.22 Phase 104 で延期を決め、v0.23 の計画で v0.24 へ移した。11-30 に確定）— Markdown（や素のテキスト）を
  読んで表記ゆれを報告・自動修正する CLI。Markdown を読むなら comrak に依存し、コードブロック・URL を除く決めごと
  （setoka-core の `extract_text_spans` と同じにするか）と、用語辞書の書き方（設定ファイル）を決める
- **API 仕様の検査（`setoka check` / amanatsu の `check`）で文書の中の参照も見る**（v0.22 Phase 103 のレビューで
  分かった）— 今は別ファイルへの `$ref` の読み込みとパースまでで、`#/components/schemas/Nope` のように指す先が無い
  参照や循環は、描画で注記になるだけで check は何も言わない。足すと check の出力が増える（新しい診断）。参照ファイルの
  上限に読めなかったファイルも数えるか（今は読めたファイルだけ）も一緒に決める
- ~~**mikan も書き込みの口の縛りに入れる**~~ → v0.23 Phase 114（12-13。`lib.rs` に属性を足し、`crates/mikan/clippy.toml` を消した）（v0.22 Phase 106 で決めた）— 今は
  `crates/mikan/clippy.toml` でワークスペースの `clippy.toml` の縛り（R8）を外している。vaporetto 0.7 への更新か mikan の版上げで
  wasm を作り直すときに、mikan の `lib.rs` に `#![cfg_attr(test, allow(clippy::disallowed_methods))]` を足して
  `crates/mikan/clippy.toml` を消す（src を変えるので wasm の作り直しと同じ PR にする）。mikan の publish より前に行う
- **ci.yml のシェルの e2e を Windows でも動かす**（v0.24 の候補。v0.22 Phase 101 で延期を決め、v0.23 の計画で v0.24 へ移した。11-30 に確定）— 今の
  Windows・macOS の CLI の確認は setoka-cli の結合テスト（`crates/setoka-cli/tests/`）だけで、ci.yml の e2e（bash。
  Linux だけ）が見ている build の報告・リンクの遮断・外部リンク検査などは Windows で動かしていない。パスと改行の
  違いで直す所が多い
  - あわせて、e2e を docs ゲート（`scripts/docs-gates.sh`）と同じくスクリプトにして、ci.yml と verify スキルから呼ぶか
    決める（v0.22 Phase 107 で延期した。verify スキルの 6 節は今も ci.yml の e2e の一部を手で写している）
- **client 描画の Mermaid の書き間違いを check で報告する**（v0.24 の候補。v0.23 の計画で v0.24 へ移した（11-30 に確定）。setoka-core は tankan に依存できないので、検査は setoka-render 側に置き `rules::CHECK_ONLY` に足す。mermaid の版の判断（v0.23 Phase 115）の後）（v0.19 Phase 85 から移した）— 今は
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
  - ⬜ **E5 静的ファイルを毎回全バイト読み、ページの sha256 を 1 ページ 4 回計算する**（v0.24 の候補。v0.23 の計画で v0.24 へ移した。11-30 に確定）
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
