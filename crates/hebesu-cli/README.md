# hebesu-cli 🍋

日本語の文章の**表記ゆれ**を見つけて直すコマンド。入れると `hebesu` というコマンドが使える。検査の規則は
ライブラリの [hebesu](https://crates.io/crates/hebesu) と同じ。

```console
$ hebesu docs README.md
docs/guide.md:12:5: warning[halfwidth-kana] 半角カナ「ｻｰﾊﾞ」は全角「サーバ」を推奨します
docs/api.md:3:1: warning[katakana-choon] 長音符ゆれ「ユーザ」が混在しています（…）
表記ゆれ 2 件（8 ファイルを検査）
```

## インストール

```bash
cargo install hebesu-cli
```

## 使い方

```bash
hebesu                    # 今のディレクトリの .md / .markdown / .txt を検査する
hebesu docs README.md     # ファイルやディレクトリを指定する
hebesu --fix docs         # 直せるゆれを、ファイルに書き戻して直す
hebesu --config a.toml .  # 設定ファイルを指定する
```

- **終了コード**: 0 = ゆれなし / 1 = ゆれあり（`--fix` では直せずに残ったもの）/ 2 = 実行エラー。CI に使える
- **ディレクトリ**の中では、`.` で始まるもの・`node_modules`・`target`・シンボリックリンクを飛ばす。直に指定した
  ファイルは、拡張子に依らず読む
- 列の番号は、行の先頭からの文字数（1 始まり）

## 何を検査するか

| ルール | 見つけるもの |
| --- | --- |
| `fullwidth-alphanumeric` | 全角英数字（`ＡＢＣ１２３`） |
| `halfwidth-kana` | 半角カナ（`ｻｰﾊﾞ`） |
| `katakana-choon` | 長音符のゆれの混在（`サーバ` と `サーバー`）。検査した全部のファイルで数えて、少数派を報告する |
| `term-variant` | 用語辞書のゆれ（設定に書いたものだけ） |

- **Markdown**（`.md`・`.markdown`）は、コードブロック・インラインコード・URL・HTML のタグ・数式・frontmatter を除いて
  検査する
- **ほかのファイル**は、素のテキストとして全体を検査する

`--fix` は、直した結果が別のゆれになることがあるので、直すものが無くなるまで繰り返す。長音符のゆれで、いちばん多い
表記が 2 つ以上あるときは、どれが正しいか決められないので直さずに報告する。

## 設定（`hebesu.toml`）

今のディレクトリの `hebesu.toml` を読む（無くてもよい）。

```toml
# 正しい表記 = ゆれの一覧
[terms]
"サーバー" = ["サーバ"]
"データベース" = ["DB", "ＤＢ"]

# 使わないルール
[rules]
katakana-choon = false
```

知らないキー・型の違いは、位置を添えたエラー（終了コード 2）になる。

## 制限

- 1 か所だけを検査から外す書き方（コメントでの抑制）は無い
- 文字コードは UTF-8 だけ

[setoka](https://github.com/ai-implementer/setoka) のプロジェクトでは、`setoka lint` が同じ検査を行うので、このコマンドは
要らない（用語辞書の書き方は `setoka.toml` の `[lint.terms]` と同じ）。

## ライセンス

MIT または Apache-2.0
