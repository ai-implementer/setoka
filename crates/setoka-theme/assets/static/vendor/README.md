# vendor 物の記録

このファイルは開発用の記録で、テーマの埋め込みから外している（`crates/setoka-theme/src/lib.rs`
の `#[exclude]`。dist には出ない）。利用者のサイトへ配るライセンス表記は
`THIRD-PARTY-LICENSES.txt`（`scripts/third-party-licenses.sh vendor` が mermaid と KaTeX の
材料 `crates/setoka-theme/licenses/*.txt` から組む）。

## mermaid.min.js

- 取得元: <https://registry.npmjs.org/mermaid/-/mermaid-12.4.1.tgz>（npm tarball の
  `dist/mermaid.min.js`。2026-10-10 に CDN 直取りから切り替え。中身は同一）
- ライセンス: MIT（mermaid-js/mermaid）。mermaid.min.js は 65 の npm パッケージ（60 種。
  d3・dagre・elkjs・cytoscape・DOMPurify 等。ISC・MIT・Apache-2.0・BSD-3-Clause・MPL-2.0 OR Apache-2.0・
  EPL-2.0 OR GPL-3.0-or-later）を束ねており、そのライセンス文は `crates/setoka-theme/licenses/mermaid.txt`。
  各パッケージの行にソースの入手先（package.json の repository）を載せる（elkjs の EPL-2.0 がコンパイルした形で
  配るときに求める。v0.23 Phase 115）
- 更新手順: `scripts/vendor-mermaid.sh` の `MERMAID_VERSION` と `MERMAID_ARCHIVE_SHA256` を
  セットで書き換えてリポジトリルートで実行し、このファイルの記録も更新する
  （スクリプトがアーカイブの sha256 を展開前に検証して不一致なら失敗する。束ねたパッケージは
  tarball 同梱の source map の `sources` から取り出し、各パッケージの tarball を npm の
  integrity と照合してから LICENSE を読む。jq が要る）
- 取得バージョン: 12.4.1（2026-12-13 取得。v0.23 Phase 115 で 11.17.2 から更新。12 はレイアウトの既定が ELK・
  見た目の既定が新しいものに変わったので、テーマの `mermaid-init.js` が `layout: "dagre"`・`look: "classic"` と
  flowchart・state の幅の設定で 11 の見た目を保つ。gzip 後で約 1.66 MB（11.17.2 は約 0.98 MB）。必要なブラウザは
  Safari 17.4 以降。中に入っている DOMPurify 3.4.17 の勧告 2 件は `scripts/vendor-advisories.sh` で除外している）
- アーカイブ sha256: `451500a73f3f24f6c973ba489dd12cdefa393511d14c3425037b5ba022a34dd6`
- mermaid.min.js の sha256: `9b5293fd4b93ee841010d1089147c585d2a29a7f9605070d2a0d8d3c32f90820`

> mermaid.min.js が未取得（プレースホルダ）の場合でも、ビルド・テストは
> 通る設計にしてある。` ```mermaid ` ブロックはコードのまま表示されるだけ。

## katex/

- 取得元: <https://registry.npmjs.org/katex/-/katex-0.19.1.tgz>（npm tarball の dist/）
- ライセンス: MIT（KaTeX/KaTeX）
- 更新手順: `scripts/vendor-katex.sh` の `KATEX_VERSION` と `KATEX_ARCHIVE_SHA256` を
  セットで書き換えてリポジトリルートで実行し、このファイルの記録も更新する
- 取得バージョン: 0.19.1（2026-12-13 取得。v0.23 Phase 115 で 0.18.11 から更新。0.19.0 の非互換は、フォントに無い
  文字の警告を strict の仕組みで出すようになったことだけで、テーマは `throwOnError: false` で描くので見た目は変わらない。
  katex.min.js / katex.min.css / fonts 592KB。0.18.11 は 2026-10-08 に 0.17.0 から更新し、0.18.2 で修正された
  勧告 GHSA-238p-pmpm-9mq7 に対応した）
  - 0.18.0 で KaTeX 内部の CSS クラスに接頭辞が付いた（破壊的変更）。テーマが参照する
    `.katex-display` は 0.18 でも同じ名前・同じ規則で残っている（theme.css の数式の節）
- アーカイブ sha256: `24da5a599eb2fcede2e270b99a6ff48bca816beecc95feeb84e8cccbd1bb34fd`
  （スクリプトは**展開する前**にこれを照合する。アーカイブが一致すれば中身は一意なので
  fonts 20 ファイルもこれで覆える。完成形は `katex.new` へ組んでから差し替えるため、
  失敗しても既存の同梱物は壊れない）
- 同梱物の sha256（記録用）: katex.min.js
  `fa140498b8cfc8302cbe5e7cb1bdbc1f952bc38b3fa258ede09e73edbf9a74bc` / katex.min.css
  `00e0b094171b07f58422075f469b4feac2b2f7bce1aeec943c08da4d697f4dcf`
- fonts は **woff2 のみ**同梱（css は woff2 → woff → ttf の順で参照するが、
  モダンブラウザは woff2 しか取得しない）。css が `url(fonts/...)` を相対参照する
  ため `katex/` のディレクトリ構造を崩さないこと
- ライセンス文は `crates/setoka-theme/licenses/katex.txt`（tarball の LICENSE と、フォントの
  生成元 katex-fonts の LICENSE。katex-fonts も MIT・Copyright (c) 2018 Khan Academy。
  コミット `feee984b` で固定して取得する）

> katex/ が未取得の場合でもビルド・テストは通り、数式は原文（TeX ソース）
> 表示になるだけ。
