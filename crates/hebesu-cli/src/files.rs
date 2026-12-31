//! 検査するファイルを集める

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anyhow::Context;

/// ディレクトリの中で読む拡張子
const EXTENSIONS: [&str; 3] = ["md", "markdown", "txt"];

/// Markdown として読むか（ほかは素のテキスト）
pub fn is_markdown(path: &Path) -> bool {
    has_extension(path, &EXTENSIONS[..2])
}

fn has_extension(path: &Path, extensions: &[&str]) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| extensions.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

/// 引数のパスからファイルを集める（パスの順・重複なし）。
///
/// - ファイルは、拡張子に依らず読む
/// - ディレクトリは中をたどり、`.md`・`.markdown`・`.txt` を読む。`.` で始まるもの・`node_modules`・`target`・
///   シンボリックリンクは飛ばす
pub fn collect(paths: &[PathBuf]) -> anyhow::Result<Vec<PathBuf>> {
    let mut found = BTreeSet::new();
    for path in paths {
        let meta = std::fs::metadata(path)
            .with_context(|| format!("{} を読み込めません", path.display()))?;
        if !meta.is_dir() {
            found.insert(tidy(path));
            continue;
        }
        let walk = walkdir::WalkDir::new(path)
            .into_iter()
            .filter_entry(|e| e.depth() == 0 || !is_skipped(e));
        for entry in walk {
            let entry = entry.with_context(|| format!("{} をたどれません", path.display()))?;
            if entry.file_type().is_file() && has_extension(entry.path(), &EXTENSIONS) {
                found.insert(tidy(entry.path()));
            }
        }
    }
    Ok(found.into_iter().collect())
}

fn is_skipped(entry: &walkdir::DirEntry) -> bool {
    let name = entry.file_name().to_string_lossy();
    name.starts_with('.')
        || (entry.file_type().is_dir() && matches!(&*name, "node_modules" | "target"))
}

/// `./a.md` を `a.md` にする（報告の表示と、`a.md ./a.md` の重複のため）
fn tidy(path: &Path) -> PathBuf {
    path.components()
        .filter(|c| !matches!(c, std::path::Component::CurDir))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ディレクトリは対象の拡張子だけを読みファイルは拡張子に依らない() {
        let dir = tempfile::tempdir().unwrap();
        for rel in [
            "a.md",
            "b.TXT",
            "c.rs",
            "sub/d.markdown",
            ".git/e.md",
            "node_modules/f.md",
            "target/g.md",
        ] {
            let path = dir.path().join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "x").unwrap();
        }
        let names = |paths: &[PathBuf]| -> Vec<String> {
            collect(paths)
                .unwrap()
                .iter()
                .map(|p| {
                    let rel = p.strip_prefix(dir.path()).unwrap();
                    rel.to_string_lossy().replace('\\', "/")
                })
                .collect()
        };
        assert_eq!(
            names(&[dir.path().to_path_buf()]),
            ["a.md", "b.TXT", "sub/d.markdown"]
        );
        // 同じファイルを 2 回指しても 1 回だけ。隠しディレクトリも、直に指せば読む
        assert_eq!(
            names(&[
                dir.path().join("c.rs"),
                dir.path().join("./c.rs"),
                dir.path().join(".git")
            ]),
            [".git/e.md", "c.rs"]
        );
        assert!(collect(&[dir.path().join("none.md")]).is_err());
    }
}
