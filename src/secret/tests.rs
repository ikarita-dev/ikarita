use std::collections::BTreeSet;

use super::*;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let name = format!("secret-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("a folder");
        Folder(path)
    }

    fn file(&self) -> PathBuf {
        self.0.join(NAME).join(FILE)
    }

    fn secret(&self) -> Option<[u8; LENGTH]> {
        Secret::in_cache(&self.0, &[]).map(|secret| secret.0)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_first_run_makes_the_secret_for_this_user_only() {
    let folder = Folder::new("first");
    let first = folder.secret().expect("a secret");
    assert_ne!(first, [0; LENGTH]);
    assert_eq!(folder.secret(), Some(first));
    let mode = |path: &Path| fs::metadata(path).expect("a file").permissions().mode() & 0o777;
    assert_eq!(mode(&folder.file()), 0o600);
    assert_eq!(mode(&folder.0.join(NAME)), 0o700);
    // No temporary file stays.
    let entries = fs::read_dir(folder.0.join(NAME)).expect("the folder");
    assert_eq!(entries.count(), 1);
}

#[test]
fn many_first_runs_have_one_secret() {
    for round in 0..20 {
        let folder = Folder::new(&format!("many-{round}"));
        let secrets: BTreeSet<_> = std::thread::scope(|scope| {
            let runs: Vec<_> = (0..8).map(|_| scope.spawn(|| folder.secret())).collect();
            let runs = runs.into_iter();
            runs.map(|run| run.join().expect("a run")).collect()
        });
        assert_eq!(secrets.len(), 1);
        assert!(!secrets.contains(&None));
    }
}

#[test]
fn a_file_that_is_no_secret_is_made_again() {
    let folder = Folder::new("other");
    let first = folder.secret().expect("a secret");
    fs::write(folder.file(), "short").expect("a write");
    let second = folder.secret().expect("a secret");
    assert_ne!(first, second);
    fs::set_permissions(folder.file(), fs::Permissions::from_mode(0o644)).expect("a mode");
    assert_ne!(folder.secret().expect("a secret"), second);
}

#[test]
fn a_link_a_folder_that_cannot_be_made_and_a_repository_give_no_secret() {
    let folder = Folder::new("link");
    let own = folder.secret().expect("a secret");
    let away = folder.0.join("away");
    fs::rename(folder.file(), &away).expect("a rename");
    std::os::unix::fs::symlink(&away, folder.file()).expect("a link");
    assert_eq!(folder.secret(), None);
    assert_eq!(fs::read(&away).expect("the file"), own);
    // A cache folder in a repository of somebody else.
    let folder = Folder::new("inside");
    assert!(Secret::in_cache(&folder.0.join("repo/.cache"), &[&folder.0.join("repo")]).is_none());
    assert!(!folder.0.join("repo/.cache/ikarita/secret").exists());
    fs::write(folder.0.join("file"), "").expect("a file");
    assert!(Secret::in_cache(&folder.0.join("file"), &[]).is_none());
}

#[test]
fn a_code_is_for_its_parts_and_its_secret() {
    let secret = Secret::from_bytes([7; LENGTH]);
    let code = secret.code(&[b"ab", b"c"]).expect("a code");
    assert!(secret.is_code(&[b"ab", b"c"], &code));
    assert!(!secret.is_code(&[b"a", b"bc"], &code));
    assert!(!secret.is_code(&[b"ab", b"c"], &code[..16]));
    assert!(!secret.is_code(&[b"ab", b"c"], &[]));
    assert!(!Secret::from_bytes([8; LENGTH]).is_code(&[b"ab", b"c"], &code));
    assert_eq!(format!("{secret:?}"), "Secret");
}
