#!/usr/bin/env bash
# 同梱している vendor 資産（mermaid・mermaid が束ねた npm パッケージ・KaTeX）に、
# GitHub の advisory database で既知の勧告が出ていないかを照合する（Phase 82。
# deps.yml が週次で呼ぶ。dependabot は vendor したファイルを見ないため）。
#
# 照合する版は、vendor スクリプトが書いたライセンスの記録から読む（版の一覧を別に持たない）:
#   crates/setoka-theme/licenses/mermaid.txt … 1 行目の「npm の mermaid@x.y.z」と、束ねた
#                                            パッケージの行「  - <名前> <版>（<ライセンス>）」
#   crates/setoka-theme/licenses/katex.txt   … 1 行目の「npm の katex@x.y.z」
# mermaid のモノレポ内のパッケージ（@mermaid-js/parser）は版の記録が無いので照合しない。
#
#   scripts/vendor-advisories.sh [<パッケージ>@<版> ...]
#     引数は追加で照合するパッケージ（検出できることの確認用。例: katex@0.16.0）
#
# 前提: gh（認証済み。CI では GH_TOKEN）と jq。
# 終了コード: 0 = 勧告なし / 1 = 勧告あり / 2 = 実行エラー（記録が読めない・照会できない）
set -euo pipefail
export LC_ALL=C

# 影響しないと判断した勧告。「GHSA の ID と <パッケージ>@<版>」の組で書く（版が変われば
# 除外は外れ、改めて照合される）。足すときは、影響しない理由と見直す条件をコメントに書く
IGNORE=(
  # --- mermaid 12.4.1 が束ねているパッケージ（12-13 に v0.23 Phase 115 で 11.17.2 から上げたときに、除外を
  # すべて外して照合し直した。11 系の除外 10 件のうち 8 件は 12.4.1 の版では当たらなくなった）---
  # DOMPurify の SAFE_FOR_TEMPLATES で、入れ子の <form> や対応の無い終了タグからテンプレートの式が
  # 組み直される不具合（修正は 3.4.18 と 3.5.0。12.4.1 には 3.4.17 が入っている）。同梱の mermaid.min.js の中で
  # SAFE_FOR_TEMPLATES が出てくるのは DOMPurify が設定を読む 1 か所だけで、mermaid が sanitize に渡す設定は
  # {ADD_TAGS, ADD_ATTR, HTML_INTEGRATION_POINTS}・既定・サイトの dompurifyConfig だけ。setoka の mermaid-init.js は
  # dompurifyConfig を設定しない。図のソースは SECURITY.md で信頼する前提のもの。mermaid が DOMPurify 3.4.18 以降を
  # 束ねた版を出したら上げる
  "GHSA-hrxw-jjj6-2g2j dompurify@3.4.17"
  "GHSA-qm7q-q8h9-jg8q dompurify@3.4.17"
  # es-toolkit の compat の template が、呼び出し側の options（variable・imports のキー・sourceURL）を検証せずに
  # new Function へ渡す不具合（修正は 1.53.1。12-30 に確認）。同梱の mermaid.min.js に template は入っていない
  # （source map の es-toolkit のファイルは merge・clone・memoize・isEmpty などで template は無く、template が関数を
  # 組み立てるときの文字列 sourceURL・with(obj) も出てこない）。mermaid が es-toolkit 1.53.1 以降を束ねた版か、
  # es-toolkit を含まない版に上げたら外れる。ほかの版の mermaid に上げたら、template が入っていないかを確かめ直す
  "GHSA-mc5p-3gj7-h877 es-toolkit@1.45.1"
  # js-yaml の load で、別名（*x）を並べた配列をキーにすると、つないだ文字列が入力の大きさの 2 乗で膨らみ、メモリを
  # 使い切って止まる不具合（修正は 4.3.3。12-31 に確認）。mermaid は図の frontmatter などを js-yaml で読むので、同梱の
  # mermaid.min.js でも起きる（約 44 KB の図で約 78 MB を使った）。ただし起こせるのは図のソースを書く人だけで、図の
  # ソースは SECURITY.md で信頼する前提のもの。起きることも、その図を開いた読者のブラウザのタブが止まるだけで、
  # コードの実行や情報の流出は無い。12 系の最新は 12.4.1 のまま。mermaid が js-yaml 4.3.3 以降を束ねた版を出したら上げる
  "GHSA-2xrw-5p2q-h55j js-yaml@4.3.2"
)

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LIC="$ROOT/crates/setoka-theme/licenses"

fail() {
  echo "error: $*" >&2
  exit 2
}

command -v gh >/dev/null || fail "gh が見つかりません"
command -v jq >/dev/null || fail "jq が見つかりません"

# 記録の 1 行目「… npm の <パッケージ>@<版>）」から照合対象を取り出す
top_package() {
  local got
  got="$(sed -n '1s/.*npm の \([^）]*\)）.*/\1/p' "$1")"
  if ! [[ "$got" =~ ^[@a-z0-9._/-]+@[0-9][0-9A-Za-z.+-]*$ ]]; then
    fail "$1 の 1 行目から npm の版を読めません: $(head -1 "$1")"
  fi
  echo "$got"
}

mermaid="$(top_package "$LIC/mermaid.txt")"
katex="$(top_package "$LIC/katex.txt")"
packages=("$mermaid" "$katex")

# 束ねたパッケージ。記録の見出しにある個数と、読み取れた行の数が合わなければ形式が
# 変わったとみなして止める（黙って一部だけを照合しない）
bundled="$(sed -n 's/^  - \([^ ]*\) \([0-9][^（ ]*\)（.*/\1@\2/p' "$LIC/mermaid.txt")"
expected="$(grep -o '[0-9][0-9]* 個）' "$LIC/mermaid.txt" | head -1 | grep -o '[0-9]*' || true)"
got_count="$(printf '%s\n' "$bundled" | grep -c . || true)"
if [ -z "$expected" ] || [ "$got_count" != "$expected" ]; then
  fail "mermaid.txt の束ねたパッケージを読めません（見出しの個数: ${expected:-なし} / 読み取れた行: ${got_count}）"
fi
while IFS= read -r p; do
  packages+=("$p")
done <<<"$bundled"

for p in "$@"; do
  packages+=("$p")
done

affects="$(IFS=,; echo "${packages[*]}")"
pages="$(gh api -X GET /advisories -f ecosystem=npm -f "affects=$affects" -f per_page=100 --paginate)" \
  || fail "GitHub の advisory database を照会できません"

ours_json="$(printf '%s\n' "${packages[@]}" | jq -R . | jq -s .)"
ignore_json="$(printf '%s\n' ${IGNORE[@]+"${IGNORE[@]}"} | jq -R . | jq -s 'map(select(. != ""))')"

# 取り下げ済みの勧告と除外した組を除き、勧告ごとに「どの同梱パッケージのどの版が当たったか」を
# 出す。照会は「いずれかのパッケージが影響を受ける勧告」を返すので、同名で複数の版を持つ
# パッケージ（同梱の katex と mermaid が束ねた katex など）は版の範囲で絞る。範囲の条件を
# 読めないときは当たったとみなし、どの版にも絞れなかった勧告は同名の版をすべて出す
# （照会が返した勧告を黙って落とさない）
report="$(printf '%s\n' "$pages" | jq -rs --argjson ours "$ours_json" --argjson ignore "$ignore_json" '
  def name: split("@") | .[:-1] | join("@");
  def ver: split("-")[0] | split("+")[0] | split(".") | map(tonumber? // 0) | (. + [0, 0, 0])[:3];
  # $p（name@版）が範囲（例 ">= 0.11.0, < 0.18.2"）に入るか
  def affected($p; $range):
    ($p | split("@") | last | ver) as $v
    | $range | split(",") | map(gsub("^ +| +$"; ""))
    | all(.[];
        (capture("^(?<op>[<>=]+) *(?<x>.+)$")? // {op: "?", x: "0"}) as $c
        | ($c.x | ver) as $x
        | if $c.op == ">=" then $v >= $x
          elif $c.op == ">" then $v > $x
          elif $c.op == "<=" then $v <= $x
          elif $c.op == "<" then $v < $x
          elif $c.op == "=" then $v == $x
          else true end);
  def ignored($id): ("\($id) \(.)" | IN($ignore[]));
  (reduce $ours[] as $p ({}; .[$p | name] += [$p])) as $by_name
  | add // []
  | .[]
  | select(.withdrawn_at == null)
  | . as $adv
  | [.vulnerabilities[]
      | . as $vuln
      | [($by_name[.package.name] // [])[] | select(affected(.; $vuln.vulnerable_version_range))]
      | select(. != [])
      | {vuln: $vuln, hits: .}] as $rows
  | (if $rows == [] then
       # 照会は該当と返したのに版の範囲で絞れなかった（範囲の書き方が想定外など）
       [[.vulnerabilities[] | ($by_name[.package.name] // [])[] | select(ignored($adv.ghsa_id) | not)]
        | unique | select(. != [])
        | "  対象（版の範囲で絞れなかった）: \(join(", "))"]
     else
       [$rows[]
        | [.hits[] | select(ignored($adv.ghsa_id) | not)] as $kept
        | select($kept != [])
        | "  対象: \($kept | join(", "))（影響: \(.vuln.vulnerable_version_range) / 修正: \(.vuln.first_patched_version // "なし")）"]
     end) as $lines
  | select($lines != [])
  | "\($adv.ghsa_id)（\($adv.severity)）\($adv.summary)", $lines[], "  \($adv.html_url)"
')" || fail "照会の結果を読めません"

if [ -n "$report" ]; then
  echo "vendor 資産に既知の勧告があります（照合したパッケージ: ${#packages[@]}）:" >&2
  printf '%s\n' "$report" >&2
  echo "更新するなら vendor-update スキル、影響しないなら理由を書いて IGNORE に足す" >&2
  exit 1
fi
echo "vendor 資産 ${#packages[@]} パッケージに既知の勧告はありません（${mermaid}・$katex ほか束ねた ${got_count}）"
