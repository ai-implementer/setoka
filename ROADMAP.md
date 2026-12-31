# ロードマップ

setoka の開発計画（今の版の Phase・候補）と、これまでの版の 1 行の要約。**このファイルが Phase 状態の正**
（README には現在の版と概要だけを置く）。リリース済みの版の内訳と、レビュー・見直しの記録（中身と
判断の経緯）は [ROADMAP-history.md](ROADMAP-history.md)。レビュー・見直しの未着手の項目は、下の
「レビューからの持ち越し（未着手）」で状態を管理する。

## 現在: v0.24（Phase 116〜121）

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
  `format_test` の日本語の強調・脚注のラベル・複数行の数式・情報文字列のテストが通ったら上げる。確かめるのは 121 の
  `cargo update` の時（dependabot の ignore を外すかもそこで決める）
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

### 120 検証の小さい穴 ⬜

**概要**: v0.23 の作業で見つかった、検証の小さい穴を埋める。出力は変えない。

- やること
  - 整形の冪等のコーパステスト: docs・雛形の原稿と、記法を組み合わせて作った入力で `format(format(x)) == format(x)` と、
    整形の前後で HTML が同じことを確かめる（comrak の `=1.2.0` を外すときの関門にする）
  - `scripts/*.sh` の実行権限を CI で確かめる（v0.23 Phase 115 で外れて deps のジョブで初めて気付いた）
  - 開発コンテナに、検索 wasm の作り直しの道具（wasm-bindgen-cli の musl 版・binaryen）と fuzz の C++ のコンパイラを入れるか
    決める（`.devcontainer/Dockerfile`）
- 判断点: コーパスの作り方（固定の入力 / 決まった種で作る入力）と件数 / 開発コンテナに道具を入れるか
- 工数: 小〜中

### 121 mikan と依存の追随（最後） ⬜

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
- 判断点: mikan の版（0.4.1）/ comrak を上げるか（解除の条件を満たしたとき）
- 非互換と注意: なし（通知と wasm だけ。依存の更新で出力が変われば書く）
- 工数: 小〜中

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
