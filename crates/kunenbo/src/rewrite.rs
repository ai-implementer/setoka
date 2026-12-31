//! 既にあるファイルの安全な書き換え（利用者の原稿など。出力先への書き込みは `write.rs`）

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// [`rewrite_file`] の結果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RewriteOutcome {
    Rewritten,
    /// ディスクの中身が `expected` と違うので、書かなかった
    Changed,
}

/// 既にあるファイル `path` の中身を、`expected` から `new` に書き換える（整形や自動修正の道具向け）。
///
/// - 書く直前に、ディスクの中身が `expected`（読み込んだときの中身）のままかを照合する。変わっていたら書かずに
///   [`RewriteOutcome::Changed`] を返す（エディタの保存と重なったときに、古い中身から作った結果で上書きしない）
/// - 同じディレクトリの一時ファイルへ書いてから rename する。途中で止まっても、半端な中身で残らない
/// - 読み取り専用のファイルは書き換えずにエラーにする
/// - パーミッションは元のファイルから引き継ぐ。一時ファイルは、Unix では作った時点から本人だけが読み書きできる
///
/// `path` がシンボリックリンクなら、リンクが実ファイルに置き換わる。リンクを残すなら `canonicalize` したパスを渡す。
/// ハードリンクは切れる
pub fn rewrite_file(path: &Path, expected: &str, new: &str) -> std::io::Result<RewriteOutcome> {
    if fs::read(path)? != expected.as_bytes() {
        return Ok(RewriteOutcome::Changed);
    }
    let permissions = fs::metadata(path)?.permissions();
    // rename での置き換えは、ディレクトリに書ければ読み取り専用のファイルでも通ってしまう
    if permissions.readonly() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "読み取り専用のファイルです",
        ));
    }
    let (tmp, mut file) = create_temp_beside(path)?;
    // 書き込みも権限の設定も、作ったファイルのハンドルに対して行う（パスを開き直さない）
    let written = (|| {
        file.write_all(new.as_bytes())?;
        file.set_permissions(permissions)?;
        file.sync_all()?;
        // Windows は開いたままのファイルを rename できないので先に閉じる
        drop(file);
        fs::rename(&tmp, path)
    })();
    if written.is_err() {
        // 消すのは自分で作った一時ファイルだけ
        let _ = fs::remove_file(&tmp);
    }
    written.map(|()| RewriteOutcome::Rewritten)
}

/// `path` と同じディレクトリに一時ファイルを**排他的に**作る（`create_new`。既にある名前は、
/// ファイルでもシンボリックリンクでも開かずに次の名前へ進む）。固定名へ `fs::write` すると、
/// そこに置かれたリンクを辿ってリンク先を上書きし、rename で元のファイルがそのリンクに置き換わる。
///
/// Unix では作った時点から本人だけが読み書きできる権限（600）にする。既定の権限（umask 022 なら
/// 644）で作ると、中身を書いてから元の権限へ戻すまでの間、非公開のファイルを他のユーザが読める。
/// Windows の権限はディレクトリから引き継ぐ ACL なので扱わない
fn create_temp_beside(path: &Path) -> std::io::Result<(PathBuf, fs::File)> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    for n in 0..100 {
        let tmp = path.with_file_name(format!(".{name}.kunenbo-tmp-{n}"));
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        match options.open(&tmp) {
            Ok(file) => return Ok((tmp, file)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "使える一時ファイルの名前がありません（同じ名前の一時ファイルが 100 個あります）",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 原稿の書き換えは一時ファイルを残さずパーミッションを引き継ぐ() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.md");
        std::fs::write(&path, "old\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
        }

        assert_eq!(
            rewrite_file(&path, "old\n", "new\n").unwrap(),
            RewriteOutcome::Rewritten
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new\n");
        let names: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, ["a.md"], "一時ファイルが残らない");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o640);
        }
    }

    /// 一時ファイルの名前に置かれたシンボリックリンクを辿らない（リンク先を上書きせず、
    /// 原稿もリンクに置き換わらない。自分が作っていないリンクは消さない）。PR #47 の指摘
    #[cfg(unix)]
    #[test]
    fn 一時ファイルの名前に置かれたリンクを辿らない() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.md");
        let victim = dir.path().join("victim.txt");
        std::fs::write(&path, "old\n").unwrap();
        std::fs::write(&victim, "victim\n").unwrap();
        let planted = dir.path().join(".a.md.kunenbo-tmp-0");
        std::os::unix::fs::symlink(&victim, &planted).unwrap();

        assert_eq!(
            rewrite_file(&path, "old\n", "new\n").unwrap(),
            RewriteOutcome::Rewritten
        );
        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "victim\n");
        let meta = std::fs::symlink_metadata(&path).unwrap();
        assert!(meta.file_type().is_file(), "原稿はリンクに置き換わらない");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new\n");
        assert!(
            std::fs::symlink_metadata(&planted)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(
            !dir.path().join(".a.md.kunenbo-tmp-1").exists(),
            "自分の一時ファイルは残さない"
        );
    }

    /// 一時ファイルは作った時点から本人だけが読める（本文を書く前に他のユーザから読めない）。
    /// PR #47 の再レビューの指摘
    #[cfg(unix)]
    #[test]
    fn 一時ファイルは作った時点から本人だけが読める() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.md");
        std::fs::write(&path, "old\n").unwrap();

        let (tmp, _file) = create_temp_beside(&path).unwrap();
        let mode = std::fs::metadata(&tmp).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    /// 読み込んだ後に変わったファイルは、古い中身から作った結果で上書きしない
    #[test]
    fn 読み込み後に変わったファイルは書き換えない() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.md");
        std::fs::write(&path, "edited\n").unwrap();
        assert_eq!(
            rewrite_file(&path, "old\n", "new\n").unwrap(),
            RewriteOutcome::Changed
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "edited\n");
    }

    #[test]
    fn 読み取り専用のファイルは書き換えない() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.md");
        std::fs::write(&path, "old\n").unwrap();
        let mut permissions = std::fs::metadata(&path).unwrap().permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(&path, permissions.clone()).unwrap();
        let e = rewrite_file(&path, "old\n", "new\n").unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "old\n");
        // Windows は、読み取り専用のままだと一時ディレクトリを消せない
        #[expect(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        std::fs::set_permissions(&path, permissions).unwrap();
    }
}
