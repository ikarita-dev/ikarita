//! The tests of the files that the page can read (34a, "Safety"): the exact
//! name, the links, the secrets, the size and the form of the text.

use std::os::unix::fs::symlink;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{LIMIT, Reader};

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A folder with a repository `repo` and a file `outside.txt` next to it.
fn folder(name: &str) -> Folder {
    let folder = std::env::temp_dir().join(format!("read-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("repo/docs")).expect("folder");
    std::fs::write(folder.join("outside.txt"), "OUTSIDE").expect("file");
    Folder(folder)
}

fn write(root: &Path, name: &str, bytes: impl AsRef<[u8]>) {
    let path = root.join(name);
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
    std::fs::write(path, bytes).expect("file");
}

fn ask(reader: &Reader, name: &str) -> (u16, Value) {
    let body = serde_json::json!({ "file": name }).to_string();
    let answer = reader.answer(body.as_bytes());
    let value = serde_json::from_slice(&answer.body).expect("JSON");
    (answer.status, value)
}

fn reader(root: &Path, names: &[&str]) -> Reader {
    let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
    Reader::new(root.to_owned(), &names)
}

/// The status, and the code of the error.
fn code(reader: &Reader, name: &str) -> (u16, String) {
    let (status, value) = ask(reader, name);
    let code = value["error"]["code"].as_str().unwrap_or("none");
    (status, code.to_owned())
}

#[test]
fn only_the_exact_name_of_the_list_opens() {
    let folder = folder("names");
    let root = folder.0.join("repo");
    write(&root, "docs/Caf\u{e9}.txt", "coffee");
    write(&root, "docs/not-listed.txt", "NOT LISTED");
    let reader = reader(&root, &["docs/Caf\u{e9}.txt"]);
    let (status, value) = ask(&reader, "docs/Caf\u{e9}.txt");
    assert_eq!((status, &value["text"]), (200, &"coffee".into()));
    let absolute = root.join("docs/Caf\u{e9}.txt");
    for name in [
        "docs/not-listed.txt",
        "../outside.txt",
        "docs/../../outside.txt",
        "docs/../docs/Caf\u{e9}.txt",
        "./docs/Caf\u{e9}.txt",
        "docs//Caf\u{e9}.txt",
        "/docs/Caf\u{e9}.txt",
        absolute.to_str().expect("text"),
        "/etc/hosts",
        "docs/caf\u{e9}.txt",
        "DOCS/Caf\u{e9}.txt",
        // The other Unicode form of the same letters.
        "docs/Cafe\u{301}.txt",
        "docs/Caf%C3%A9.txt",
        "docs/Caf\u{e9}.txt\0",
        "docs",
        "",
    ] {
        assert_eq!(code(&reader, name), (404, "not-listed".into()), "{name:?}");
    }
    for body in [&b""[..], b"{}", b"[]", b"{\"file\":1}", b"\xff"] {
        assert_eq!(reader.answer(body).status, 400);
    }
}

#[test]
fn no_link_leads_out_of_the_repository_or_to_a_secret() {
    let folder = folder("links");
    let root = folder.0.join("repo");
    write(&root, "docs/a.md", "# A");
    write(&root, ".env", "TOKEN=SECRET");
    write(&folder.0, "other/b.txt", "OUTSIDE");
    let link = |to: &str, at: &str| symlink(to, root.join(at)).expect("link");
    link("docs/a.md", "good.md");
    link(".env", "README.md");
    link("../outside.txt", "out.txt");
    link(
        folder.0.join("outside.txt").to_str().expect("text"),
        "absolute.txt",
    );
    link("good.md", "two.md");
    link("../other", "folder");
    link("docs", "inside");
    // By its text it is `docs/a.md`; the system goes to `../docs/a.md`.
    link("folder/../docs/a.md", "trick.md");
    link("not-there.md", "broken.md");
    let reader = reader(
        &root,
        &[
            "docs/a.md",
            ".env",
            "good.md",
            "README.md",
            "out.txt",
            "absolute.txt",
            "two.md",
            "folder/b.txt",
            "inside/a.md",
            "trick.md",
            "broken.md",
        ],
    );
    let (status, value) = ask(&reader, "good.md");
    // The page shows the name of the real file.
    assert_eq!((status, &value["file"]), (200, &"docs/a.md".into()));
    assert_eq!(code(&reader, "README.md"), (422, "secret".into()));
    for name in ["out.txt", "absolute.txt", "two.md", "trick.md", "broken.md"] {
        assert_eq!(code(&reader, name), (422, "link".into()), "{name}");
    }
    // A folder in the path is a link: also when the target is inside.
    for name in ["folder/b.txt", "inside/a.md"] {
        assert_eq!(code(&reader, name), (404, "gone".into()), "{name}");
    }
}

#[test]
fn a_secret_a_removed_file_and_a_special_file_say_so() {
    let folder = folder("kinds");
    let root = folder.0.join("repo");
    write(&root, ".env", "TOKEN=SECRET");
    write(&root, ".env.example", "TOKEN=");
    let _listener = UnixListener::bind(root.join("socket")).expect("a socket");
    let reader = reader(
        &root,
        &[".env", ".env.example", "socket", "docs", "gone.txt"],
    );
    let (status, value) = ask(&reader, ".env");
    assert_eq!(status, 422);
    assert!(!value.to_string().contains("SECRET"));
    assert_eq!(
        value["error"]["message"],
        format!(
            "{} does not show this kind of file, because it usually holds a password or a key.",
            ikarita_model::NAME
        )
    );
    assert_eq!(ask(&reader, ".env.example").1["text"], "TOKEN=");
    assert_eq!(code(&reader, "gone.txt"), (404, "gone".into()));
    // The server never opens a socket.
    for name in ["socket", "docs"] {
        assert_eq!(code(&reader, name), (422, "not-a-file".into()), "{name}");
    }
}

#[test]
fn the_size_and_the_form_of_the_text() {
    let folder = folder("form");
    let root = folder.0.join("repo");
    let limit = usize::try_from(LIMIT).expect("a number");
    write(&root, "full.txt", "a".repeat(limit));
    write(&root, "large.txt", "a".repeat(limit + 1));
    write(&root, "binary", b"a\0b");
    write(&root, "latin.txt", b"caf\xe9");
    write(&root, "windows.txt", "\u{feff}a\r\nb\r\n");
    let reader = reader(
        &root,
        &[
            "full.txt",
            "large.txt",
            "binary",
            "latin.txt",
            "windows.txt",
        ],
    );
    assert_eq!(ask(&reader, "full.txt").0, 200);
    assert_eq!(code(&reader, "large.txt"), (422, "large".into()));
    assert_eq!(code(&reader, "binary"), (422, "not-text".into()));
    assert_eq!(code(&reader, "latin.txt"), (422, "not-text".into()));
    assert_eq!(ask(&reader, "windows.txt").1["text"], "a\nb\n");
}

/// The text is the one of the click.
#[test]
fn a_file_is_read_again_at_each_request() {
    let folder = folder("now");
    let root = folder.0.join("repo");
    let reader = reader(&root, &["a.md"]);
    write(&root, "a.md", "one");
    assert_eq!(ask(&reader, "a.md").1["tree"][0][1], "one");
    write(&root, "a.md", "two");
    assert_eq!(ask(&reader, "a.md").1["tree"][0][1], "two");
}
