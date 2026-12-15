//! The page file (10c): its name, its folder, the cleanup and `--out`.

use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use super::{out_file, page_name, pages_folder, remove_old_pages, write_page};

fn folder(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("page-file-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).expect("a folder");
    path.canonicalize().expect("a real folder")
}

#[test]
fn the_name_has_the_folder_name_and_a_hash_of_the_root() {
    let base = folder("name");
    let one = base.join("a/example-shop");
    let two = base.join("b/example-shop");
    let odd = base.join("c/ex ample+é");
    for path in [&one, &two, &odd] {
        fs::create_dir_all(path).expect("a folder");
    }
    let (a, b) = (page_name(&one), page_name(&two));
    assert!(
        a.starts_with("example-shop-") && a.ends_with(".html"),
        "{a}"
    );
    assert_eq!(a.len(), "example-shop-".len() + 12 + ".html".len());
    assert_ne!(a, b, "two repositories with the same folder name");
    assert!(
        page_name(&odd).starts_with("ex_ample___-"),
        "{}",
        page_name(&odd)
    );
    let long = base.join("x".repeat(80));
    fs::create_dir_all(&long).expect("a folder");
    assert!(page_name(&long).starts_with(&format!("{}-", "x".repeat(60))));
    let _ = fs::remove_dir_all(base);
}

#[test]
fn the_folder_of_the_pages() {
    let env = |pairs: &[(&str, &str)]| -> Vec<(OsString, OsString)> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).into(), (*v).into()))
            .collect()
    };
    let here = Path::new("/work");
    assert_eq!(
        pages_folder(&env(&[]), here).expect_err("no home").code,
        "no-cache-folder"
    );
    assert_eq!(
        pages_folder(&env(&[("HOME", "")]), here)
            .expect_err("no home")
            .code,
        "no-cache-folder"
    );
    let found =
        pages_folder(&env(&[("HOME", "/h"), ("XDG_CACHE_HOME", "/x")]), here).expect("a folder");
    let expected = if cfg!(target_os = "macos") {
        "/h/Library/Caches/ikarita/pages"
    } else {
        "/x/ikarita/pages"
    };
    assert_eq!(found, Path::new(expected));
    if !cfg!(target_os = "macos") {
        let relative = pages_folder(&env(&[("HOME", "/h"), ("XDG_CACHE_HOME", "x")]), here);
        assert_eq!(
            relative.expect("a folder"),
            Path::new("/h/.cache/ikarita/pages")
        );
    }
}

#[test]
fn the_page_is_private_and_old_pages_go() {
    use std::os::unix::fs::PermissionsExt;
    let base = folder("write");
    let pages = base.join("cache/pages");
    let path = write_page(&pages, "a-1.html", b"one").expect("a page");
    assert_eq!(fs::read(&path).expect("the page"), b"one");
    let mode = |path: &Path| fs::metadata(path).expect("meta").permissions().mode() & 0o777;
    assert_eq!(mode(&path), 0o600);
    assert_eq!(mode(&pages), 0o700);
    write_page(&pages, "a-1.html", b"two").expect("a page");
    assert_eq!(fs::read(&path).expect("the page"), b"two");
    fs::write(pages.join("note.txt"), "x").expect("a file");
    let later = SystemTime::now() + Duration::from_secs(31 * 24 * 3600);
    remove_old_pages(&pages, later);
    assert!(!path.exists(), "an old page is deleted");
    assert!(pages.join("note.txt").exists(), "only pages are deleted");
    let names: Vec<_> = fs::read_dir(&pages)
        .expect("the folder")
        .flatten()
        .collect();
    assert_eq!(names.len(), 1, "no temporary file stays");
    let _ = fs::remove_dir_all(base);
}

#[test]
fn out_refuses_a_folder_and_the_map_folder() {
    let base = folder("out");
    let root = base.join("repo");
    fs::create_dir_all(root.join("docs/ikarita")).expect("the map folder");
    let code = |out: &str| out_file(&root, out, &root).expect_err("refused").code;
    assert_eq!(code("docs"), "out-is-folder");
    assert_eq!(code("new/"), "out-is-folder");
    assert_eq!(code("docs/ikarita/map.html"), "out-in-map-folder");
    assert_eq!(code("./docs/x/../ikarita/map.html"), "out-in-map-folder");
    let inside = out_file(&root.join("docs"), "ikarita/a.html", &root);
    assert_eq!(inside.expect_err("refused").code, "out-in-map-folder");
    assert_eq!(
        out_file(&root, "map.html", &root).expect("a file"),
        root.join("map.html")
    );
    let _ = fs::remove_dir_all(base);
}
