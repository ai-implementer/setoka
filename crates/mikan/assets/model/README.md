# vendor 物の記録: vaporetto 学習済みモデル

## bccwj-suw_c1.0.model.zst

- 取得元: <https://github.com/daac-tools/vaporetto/releases/tag/v0.7.0>
  （vaporetto 本体の v0.7.0 のリリースに添付の `bccwj-suw_c1.0.tar.xz` に同梱の `.model.zst`。vaporetto 0.7 の形式。
  上流が vaporetto-models v0.5.0 の同じモデルを `convert_bincode_model` で変換したもので、分かち書きは変わらない。
  v0.23 Phase 114 で差し替えた。それまでは vaporetto-models v0.5.0 の 0.6 の形式）
- ライセンス: **MIT OR Apache-2.0**（アーカイブ同梱の LICENSE-MIT / LICENSE-APACHE を確認済み。
  BCCWJ 由来だが NINJAL との共同研究成果としてこのライセンスで配布されている）
- ライセンス文: アーカイブ同梱の `LICENSE`（著作権者の表示）/ `LICENSE-MIT` / `LICENSE-APACHE` をこのディレクトリに
  そのまま置いている（2026-10-10 から。`LICENSE` は 2026-12-31 から。スクリプトがモデルと一緒に取り出す）。mikan の
  crate に入り、dist の `_search/THIRD-PARTY-LICENSES.txt` にも載る
- 取得日: 2026-12-13（0.6 の形式のものは 2026-07-04）
- アーカイブ（`bccwj-suw_c1.0.tar.xz`）sha256:
  `aa2c8f5d8f0e45ef0f84b807b5a75774ab4d3c836a709947deb6aefd2298bb94`
  （スクリプトは**展開する前**にこれを照合する）
- モデル本体 sha256: `87a9226c0628d1f14b328dd35d598450a193f5f1fa7d917328fdf39121bc1c5a`
- 圧縮サイズ: 364KB（zstd。**伸長せずこのまま** dist の `_search/model.zst` として配信し、
  ネイティブ／wasm の両側で同一バイトから読み込む＝トークナイザ整合の保証）
- 更新手順: `scripts/vendor-vaporetto-model.sh` の `VERSION`（vaporetto 本体のリリースのタグ）/ `MODEL` と
  `VAPORETTO_ARCHIVE_SHA256` をセットで書き換えて実行し、本ファイルを更新する

> 辞書なし SUW（短単位）モデル。UniDic 入りモデル（約 6MB、BSD-3-Clause）より
> 精度は下がるが、クライアント配布サイズを優先して採用（検索は読者のブラウザがこのモデルを
> 取得してから動くので、6MB では初回の検索が遅くなる）。
> `setoka.toml` の `search.dictionary` に `.model.zst` のパスを指定すれば差し替え可能。
