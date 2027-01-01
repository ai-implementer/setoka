//! `setoka fmt` が原稿を壊さないことを、固定の例と、決まった種から作る原稿で確かめる（v0.24 Phase 120）。
//!
//! 確かめる条件:
//! 1. もう一度整形しても変わらない
//! 2. 本文の HTML・目次・図表のラベルが整形の前後で同じ（参照されていない脚注は、参照を足して比べる）
//! 3. frontmatter のバイト列が変わらない
//! 4. 改行コードが変わらない（CRLF の原稿の結果は、LF の原稿の結果を CRLF にしたものと同じ）
//! 5. lint の結果（抑制コメントの対象を含む）が変わらない
//!
//! 種と件数は環境変数で変えられる（開発中に範囲を広げるとき）:
//! `FORMAT_CORPUS_SEED=7 FORMAT_CORPUS_COUNT=20000 cargo test -p setoka-core --test format_corpus -- --nocapture`

// 結合テストは書き込みの口の縛り（ワークスペースの clippy.toml。v0.22 Phase 106）の対象外
#![allow(clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use setoka_core::{
    LintOptions, MarkdownOptions, NoopCodeBlockRenderer, NoopUrlRewriter, Page, apply_suppressions,
    build_source_pages, format_document, lint_page, render_body_html,
};

const COUNT: usize = 2000;
const SEED: u64 = 120;

/// 原稿をまとめて読む（1 件ずつ一時ディレクトリを作ると遅い）
fn pages_of(sources: &[String], opts: &MarkdownOptions) -> Vec<Page> {
    let dir = tempfile::tempdir().unwrap();
    for (i, source) in sources.iter().enumerate() {
        fs::write(dir.path().join(format!("p{i:06}.md")), source).unwrap();
    }
    let mut pages = build_source_pages(dir.path(), &[], opts).unwrap();
    pages.sort_by(|a, b| a.rel.cmp(&b.rel));
    assert_eq!(pages.len(), sources.len());
    pages
}

/// 用語辞書は、文字参照や記号を含む語も当たるように選ぶ
fn lint_options() -> LintOptions {
    let term = |to: &str, from: &str| (to.to_string(), vec![from.to_string()]);
    LintOptions {
        terms: [
            term("Cpp", "C++"),
            term("二", "2"),
            term("サーバ", "サーバー"),
            term("Node.js", "Node"),
            term("GitHub", "Hub"),
            term("HubSpot", "Hub"),
        ]
        .into(),
        ..LintOptions::default()
    }
}

fn format(page: &Page, opts: &MarkdownOptions) -> String {
    format_document(page, opts, &lint_options()).unwrap()
}

/// 整形で変わってはいけないもの
fn meaning(page: &Page, opts: &MarkdownOptions) -> String {
    let html = render_body_html(page, opts, &NoopCodeBlockRenderer, &NoopUrlRewriter, None)
        .unwrap()
        .html;
    let lint = lint_options();
    let diags = lint_page(page, opts, &lint).unwrap();
    let kept = apply_suppressions(diags, std::slice::from_ref(page), opts, &lint);
    let mut diags: Vec<String> = kept
        .diags
        .iter()
        // 文言の中の行番号（「最初の h1 は 3 行目」）は整形で動く
        .map(|d| {
            format!(
                "{} {:?} {}",
                d.rule.id,
                d.fix,
                d.message.replace(|c: char| c.is_ascii_digit(), "")
            )
        })
        .collect();
    diags.sort();
    // 見出しの位置は整形で動く
    let toc: Vec<String> = page
        .toc
        .iter()
        .map(|t| format!("{} {} #{}", t.level, t.text, t.id))
        .collect();
    let labels: Vec<String> = page
        .labels
        .iter()
        .map(|l| format!("{:?} {} {} #{}", l.kind, l.number, l.text, l.id))
        .collect();
    // 記号の違う箇条書きが続くと、整形は間に `<!-- end list -->` を入れて分ける（表示は変わらない）
    let mut html = html.replace("<!-- end list -->\n", "");
    // 定義リストの説明の前に空行が足され、説明が段落になることがある（format_test が決めている）
    if html.contains("<dl>") {
        html = html
            .replace("</p>\n<p>", "\u{b6}")
            .replace("<dd>\n", "<dd>")
            .replace("<p>", "")
            .replace("</p>", "")
            .replace('\n', "");
    }
    format!(
        "{html}\n--- 目次\n{}\n--- ラベル\n{}\n--- lint（抑制 {}）\n{}",
        toc.join("\n"),
        labels.join("\n"),
        kept.suppressed,
        diags.join("\n")
    )
}

/// 満たさない条件（原稿の番号 → 説明）。原稿は LF
fn problems(sources: &[String], opts: &MarkdownOptions) -> BTreeMap<usize, String> {
    let mut out = BTreeMap::new();
    let before = pages_of(sources, opts);
    let once: Vec<String> = before.iter().map(|p| format(p, opts)).collect();
    let after = pages_of(&once, opts);
    let crlf: Vec<String> = sources.iter().map(|s| s.replace('\n', "\r\n")).collect();
    let crlf = pages_of(&crlf, opts);
    // 参照されていない脚注は表示されないので、参照を足して比べる
    let refer = |texts: &[String]| -> Vec<String> {
        let notes = |(source, text): (&String, &String)| match opts.gfm && source.contains("[^") {
            true => {
                let at = frontmatter(text).map_or(0, |f| f.len() + "---\n\n---\n".len());
                let (front, body) = text.split_at(at);
                format!("{front}\n# 参照[^0][^1][^2]\n\n{body}")
            }
            false => String::new(),
        };
        sources.iter().zip(texts).map(notes).collect()
    };
    let before_notes = pages_of(&refer(sources), opts);
    let after_notes = pages_of(&refer(&once), opts);
    for i in 0..sources.len() {
        let whole = |page: &Page, notes: &Page| meaning(page, opts) + &meaning(notes, opts);
        let a = whole(&before[i], &before_notes[i]);
        let b = whole(&after[i], &after_notes[i]);
        let twice = format(&after[i], opts);
        let problem = if twice != once[i] {
            format!("冪等でない\n--- 2 回目\n{twice}")
        } else if a != b {
            let (x, y) = first_difference(&a, &b);
            format!("意味が変わる\n  前: {x}\n  後: {y}")
        } else if frontmatter(&sources[i]) != frontmatter(&once[i]) {
            "frontmatter が変わる".to_string()
        } else if format(&crlf[i], opts) != once[i].replace('\n', "\r\n") {
            "CRLF の原稿の結果が違う".to_string()
        } else {
            continue;
        };
        out.insert(i, format!("{problem}\n--- 整形後\n{}", once[i]));
    }
    out
}

fn first_difference(a: &str, b: &str) -> (String, String) {
    let (mut a, mut b) = (a.lines(), b.lines());
    loop {
        match (a.next(), b.next()) {
            (x, y) if x == y && x.is_some() => {}
            (x, y) => {
                return (
                    x.unwrap_or("（終わり）").to_string(),
                    y.unwrap_or("（終わり）").to_string(),
                );
            }
        }
    }
}

fn frontmatter(source: &str) -> Option<&str> {
    let rest = source.strip_prefix("---\n")?;
    Some(&rest[..rest.find("\n---\n")?])
}

/// 同じ条件を破ったまま、原稿を短くする
fn shrink(source: &str, opts: &MarkdownOptions) -> String {
    let kind = |s: &str| {
        if !s.ends_with('\n') {
            return None;
        }
        // 短くした原稿は読めないこともある（frontmatter の書き間違いなど）
        std::panic::catch_unwind(|| problems(&[s.to_string()], opts))
            .ok()?
            .remove(&0)
            .map(|p| p.lines().next().unwrap().to_string())
    };
    let target = kind(source);
    let mut now: Vec<char> = source.chars().collect();
    let mut size = now.len() / 2;
    while size > 0 {
        let mut at = 0;
        while at < now.len() {
            let end = (at + size).min(now.len());
            let mut shorter = now.clone();
            shorter.drain(at..end);
            if kind(&shorter.iter().collect::<String>()) == target {
                now = shorter;
            } else {
                at += size;
            }
        }
        size /= 2;
    }
    now.into_iter().collect()
}

fn assert_sound(sources: &[String], opts: &MarkdownOptions) {
    let found = problems(sources, opts);
    let shown: Vec<String> = found
        .keys()
        .take(5)
        .map(|&i| {
            let short = shrink(&sources[i], opts);
            let why = problems(std::slice::from_ref(&short), opts).remove(&0);
            format!("=== {i}\n{short}\n--- {}", why.unwrap_or_default())
        })
        .collect();
    assert!(
        found.is_empty(),
        "{} 件中 {} 件が条件を満たさない（最初の {} 件を短くしたもの）\n{}",
        sources.len(),
        found.len(),
        shown.len(),
        shown.join("\n")
    );
}

/// 決まった種の乱数（xorshift64*）。結果が環境や依存の版で変わらないよう、ここに持つ
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as usize % n
    }

    fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.below(from.len())]
    }
}

/// 文字に戻ると表記ゆれの検査の結果が変わり、整形を見送る語。多いと見送ってばかりになるので、たまに混ぜる
const REFERENCES: &[&str] = &[
    "&#50;",
    "&#xFF21;",
    "&#xFF76;",
    "&#xFF65;",
    "C&#43;&#43;",
    "サ&#12540;バー",
    "Node&#46;js",
    "&#78;ode",
    "GitHub&#83;pot",
    "&#72;ubSpot",
];

const WORDS: &[&str] = &[
    "本文",
    "「引用」",
    "重要です。",
    "（注）",
    "word",
    "ＡＢＣ",
    "サーバー",
    "100%",
    "1.",
    "-",
    "+",
    "#",
    "\\*",
    "\\_",
    "\\#",
    "\\|",
    "\\[x\\]",
    "\\$5",
    "$100",
    "&amp;",
    "&lt;b&gt;",
    "&copy;",
    "Node",
    "GitHub",
    "caf&eacute;",
    "www.example.com/ＡＢＣ",
    "&nbsp;",
    "`code`",
    "`` a`b ``",
    "`a | b`",
    "$x^2$",
    "$a_b$",
    "$$y$$",
    "$`z`$",
    "https://example.com/a_b?x=1&y=2",
    "<https://example.com/パス>",
    "www.example.com",
    "a@example.com",
    "[a@example.com](mailto:a@example.com)",
    "[tel:０９０](tel:０９０)",
    "s3://b/**/x",
    "file:///tmp/_a_/b.md",
    "[文言](a.md)",
    "[題](a.md \"題 & 名\")",
    "[空白](<a b.md>)",
    "![図](img.png)",
    "[参照][ref]",
    "[ref]",
    "[^1]",
    "<b>強い</b>",
    "<br>",
    "<!-- 注 -->",
    "{#fig:x}",
    "[!NOTE]",
    "snake_case_name",
    "2*3*4",
    "~",
    "!",
    ":",
    "@fig:x",
    "[](#fig:x)",
    "\u{3000}",
];

/// 1 行の文章。語どうしを隣り合わせ、装飾を入れ子にする
fn inline(r: &mut Random, depth: usize) -> String {
    let mut out = String::new();
    for _ in 0..1 + r.below(4) {
        let word = if depth > 0 && r.below(3) == 0 {
            let inner = inline(r, depth - 1);
            let inner = inner.trim();
            match r.below(6) {
                0 | 1 => format!("**{inner}**"),
                2 => format!("*{inner}*"),
                3 => format!("~~{inner}~~"),
                4 => format!("[{inner}](b.md)"),
                _ => format!("_{inner}_"),
            }
        } else {
            let words = if r.below(40) == 0 { REFERENCES } else { WORDS };
            r.pick(words).to_string()
        };
        out.push_str(&word);
        out.push_str(r.pick(&["", "", " ", "の", "、"]));
    }
    out
}

fn indent(text: &str, first: &str, rest: &str) -> String {
    text.lines()
        .enumerate()
        .map(|(i, line)| match (i, line.is_empty()) {
            (0, _) => format!("{first}{line}\n"),
            (_, true) => format!("{}\n", rest.trim_end()),
            _ => format!("{rest}{line}\n"),
        })
        .collect()
}

fn block(r: &mut Random, depth: usize) -> String {
    let line = |r: &mut Random| inline(r, 2);
    if depth > 0 && r.below(3) == 0 {
        let inner = blocks(r, depth - 1, 2);
        return match r.below(6) {
            0 => indent(&inner, "> ", "> "),
            1 => indent(&inner, "- ", "  "),
            2 => indent(&inner, "* ", "  "),
            3 => indent(&inner, "3. ", "   "),
            4 => indent(&format!("[!NOTE]- 題\n{inner}"), "> ", "> "),
            _ => format!("用語\n\n{}", indent(&inner, ": ", "  ")),
        };
    }
    match r.below(27) {
        0..=3 => format!("{}\n", line(r)),
        4 => format!("{}\n{}\n", line(r), line(r)),
        5 => format!("{}  \n{}\\\n{}\n", line(r), line(r), line(r)),
        6 => format!("{} {}\n", r.pick(&["#", "##", "###"]), line(r)),
        7 => format!("{}\n{}\n", line(r), r.pick(&["===", "---"])),
        8 => format!(
            "{m} {}\n{m} {}\n",
            line(r),
            line(r),
            m = r.pick(&["-", "*", "+"])
        ),
        9 => format!("1. {}\n2. {}\n", line(r), line(r)),
        10 => format!("- [ ] {}\n- [x] {}\n", line(r), line(r)),
        11 => format!(
            "| 列 | 名 |\n| :-- | --: |\n| {} | {} |\n",
            line(r),
            line(r)
        ),
        12 => format!(
            "```{}\n{}\n```\n",
            r.pick(&[
                "",
                "rust",
                "rust title=\"A & B\" {1,3-4}",
                "text file=\"a.rs\" lines=\"1-2\"",
                "include\nfile: a.md",
                "mermaid",
                "math",
            ]),
            r.pick(&[
                "let a = 1;",
                "# a",
                "    x\n\ny",
                "$x$ {#fig:x}",
                "<!-- setoka-lint-disable-next-line term-variant -->\n\n> [!NOTE] - 題",
            ])
        ),
        13 => format!("~~~~ruby\n```\n{}\n```\n~~~~\n", r.pick(WORDS)),
        14 => format!("    {}\n", r.pick(WORDS)),
        15 => format!(
            "{}: {} {{#{}:x{}}}\n",
            r.pick(&["Figure", "Table", "図", "表", "リスト"]),
            line(r),
            r.pick(&["fig", "tbl"]),
            r.below(9)
        ),
        16 => format!(
            "<!-- setoka-lint-disable-next-line fullwidth-alphanumeric -->{}{}\n",
            r.pick(&["\n", "\n\n"]),
            line(r)
        ),
        17 => format!(
            "> [!{}]{} {}\n> {}\n",
            r.pick(&["NOTE", "WARNING"]),
            r.pick(&["", "-", "+"]),
            line(r),
            line(r)
        ),
        18 => format!(
            "{}\n",
            r.pick(&[
                "<div>\n生の **HTML**\n</div>",
                "<!-- 注 -->",
                "***",
                "- - -",
                "$$\nx_1 + y\n$$",
                "<details>\n\n中\n\n</details>",
            ])
        ),
        // 別のエージェントの確認で見つけた書き方
        19 => format!("- [ ]\n- [x]\n\n{}\n", line(r)),
        20 => format!(
            "<!-- setoka-lint-disable-next-line fullwidth-alphanumeric -->\n{}[^{}]: {}\n",
            r.pick(&["", "", "    "]),
            r.below(3),
            line(r)
        ),
        21 => format!(
            "| 列 | 名 |\n|---|---|\n| {}|{} | 余り |\n",
            line(r),
            line(r)
        ),
        // 警告の数と表記は同じで、行や候補だけが変わる組み合わせ（語を別々に選ぶと、まず出ない）
        25 => {
            let pair = r.pick(&[
                "Node&#46;js {}\n&#78;ode",
                "&#78;ode {}\nNode&#46;js",
                "GitHub&#83;pot {}\n&#72;ubSpot",
                "GitHub&#83;pot {} &#72;ubSpot",
                "&#xFF21; {}\nＡ",
            ]);
            format!(
                "{}{}\n",
                r.pick(&["", "<!-- setoka-lint-disable-next-line term-variant -->\n"]),
                pair.replace("{}", r.pick(&["と", "`x`", "**強調**"]))
            )
        }
        22 => format!(
            "[^{}]:\n{}",
            r.below(3),
            indent(&block(r, 0), "    ", "    ")
        ),
        23 => format!("[^{}]: {}\n", r.below(3), line(r)),
        24 => format!(
            "<!-- setoka-lint-disable-next-line fullwidth-alphanumeric -->\n\n    {}\n\n{}\n",
            r.pick(&["[^1]:", "<!-- end list -->"]),
            line(r)
        ),
        _ => format!("用語\n{}: {}\n", r.pick(&["", "\n"]), line(r)),
    }
}

fn blocks(r: &mut Random, depth: usize, most: usize) -> String {
    let count = 1 + r.below(most);
    let parts: Vec<String> = (0..count).map(|_| block(r, depth)).collect();
    parts.join(r.pick(&["\n", "\n", "\n", ""]))
}

fn manuscript(r: &mut Random) -> String {
    let front = r.pick(&[
        "",
        "---\ntitle: \"題\"\n---\n\n",
        "---\n# 注\ntitle: 題\ntags: [a,  b]\n---\n",
    ]);
    let body = blocks(r, 2, 4);
    let tail = r.pick(&["", "\n[ref]: https://example.com/ref \"参照\"\n"]);
    let notes = r.pick(&["", "\n[^1]: 脚注の *説明*\n"]);
    format!("{front}{body}{tail}{notes}")
}

#[test]
fn 作った原稿は整形で壊れない() {
    let number = |name, default| {
        std::env::var(name).map_or(default, |v| v.parse().expect("環境変数は整数で書く"))
    };
    let mut r = Random(number("FORMAT_CORPUS_SEED", SEED).max(1));
    let count = number("FORMAT_CORPUS_COUNT", COUNT as u64) as usize;
    let default = MarkdownOptions::default;
    // 設定で切った記法は、同じ原稿でも別の構文になる
    let mut jobs = Vec::new();
    for (opts, count) in [
        (default(), count),
        (
            MarkdownOptions {
                gfm: false,
                ..default()
            },
            count / 4,
        ),
        (
            MarkdownOptions {
                math: false,
                ..default()
            },
            count / 4,
        ),
    ] {
        let sources: Vec<String> = (0..count).map(|_| manuscript(&mut r)).collect();
        jobs.extend(
            sources
                .chunks(count.div_ceil(4).max(1))
                .map(|c| (opts.clone(), c.to_vec())),
        );
    }
    let same: usize = std::thread::scope(|scope| {
        let check = |(opts, sources): &(MarkdownOptions, Vec<String>)| {
            assert_sound(sources, opts);
            let pages = pages_of(sources, opts);
            pages.iter().filter(|p| format(p, opts) == p.source).count()
        };
        let running: Vec<_> = jobs
            .iter()
            .map(|job| scope.spawn(move || check(job)))
            .collect();
        running
            .into_iter()
            .map(|t| t.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .sum()
    });
    // 整形できない原稿は元のまま返る。そればかりになって、上の検査が空振りしていないこと
    let all: usize = jobs.iter().map(|(_, sources)| sources.len()).sum();
    println!("{all} 件中 {same} 件は整形で変わらない");
    assert!(same * 100 < all * 55, "{same} 件が整形されない");
}

/// docs サイトと雛形の原稿
#[test]
fn docs_と雛形の原稿は整形で壊れない() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for dir in ["docs/content", "crates/setoka-cli/scaffold"] {
        collect(&root.join(dir), &mut files);
    }
    assert!(files.len() > 25, "原稿が見つからない: {}", files.len());
    let sources: Vec<String> = files
        .iter()
        .map(|f| fs::read_to_string(f).unwrap().replace("\r\n", "\n"))
        .collect();
    let opts = MarkdownOptions::default();
    assert_sound(&sources, &opts);
    // 整形を見送っても原稿のまま返るので、必ず変わる行（`***`）を足して、見送っていないことを確かめる
    let probed: Vec<String> = sources.iter().map(|s| format!("{s}\n***\n")).collect();
    for (page, file) in pages_of(&probed, &opts).iter().zip(&files) {
        assert_ne!(
            format(page, &opts),
            page.source,
            "整形を見送った: {}",
            file.display()
        );
    }
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
    out.sort();
}
