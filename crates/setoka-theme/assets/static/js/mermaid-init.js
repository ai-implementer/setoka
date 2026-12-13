// Mermaid のクライアント描画。
// ダークモード切替（html[data-theme] の変化）を監視して同じ図を再描画する。
// mermaid.run() は描画時に要素の中身を SVG へ差し替えるため、
// 初回に元ソースを退避しておき、再描画前に戻す。
(function () {
  if (!window.mermaid) return;
  var blocks = Array.prototype.slice.call(document.querySelectorAll("pre.mermaid"));
  if (blocks.length === 0) return;
  blocks.forEach(function (el) {
    el.dataset.mermaidSource = el.textContent;
  });

  // data-theme が無いあいだは OS の設定に従う（CSS の prefers-color-scheme と同じ判定）
  var osDark = window.matchMedia("(prefers-color-scheme: dark)");

  function isDark() {
    var theme = document.documentElement.dataset.theme;
    return theme ? theme === "dark" : osDark.matches;
  }

  function render() {
    window.mermaid.initialize({
      startOnLoad: false,
      theme: isDark() ? "dark" : "default",
      // mermaid 12 の既定（レイアウト ELK・新しい見た目・ラベルの折り返し幅 120・箱の最小幅 120）ではなく、11 までの
      // 見た目を保つ。tankan の SSR の図（docs など backend = "ssr" のサイト）とも見た目をそろえる（v0.23 Phase 115。
      // 雛形の「記法の例」の flowchart・sequence・gantt・ER・state・pie は 11 とピクセル単位で同じになる。mindmap は
      // 全体の layout に従って木の形になる）
      layout: "dagre",
      look: "classic",
      flowchart: { wrappingWidth: 200, minNodeWidth: 0 },
      state: { minNodeWidth: 0 },
    });
    window.mermaid.run();
  }

  function rerender() {
    blocks.forEach(function (el) {
      el.removeAttribute("data-processed");
      el.textContent = el.dataset.mermaidSource;
    });
    render();
  }

  render();

  // theme.js（ボタン）以外の切替経路にも追従できるよう属性変化を監視する
  new MutationObserver(rerender).observe(document.documentElement, {
    attributes: true,
    attributeFilter: ["data-theme"],
  });
  // 明示の選択が無いときは OS 側の切替にも追従する
  osDark.addEventListener("change", function () {
    if (!document.documentElement.dataset.theme) rerender();
  });
})();
