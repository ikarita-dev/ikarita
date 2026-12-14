//! The read of a small regular file: a link, a socket and a folder are
//! not read, and the read stops after the limit. The tests of the
//! commands check a FIFO (`skill_errors`).

use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::os::unix::net::UnixListener;
use std::path::PathBuf;

use super::read_regular;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("regular-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("a folder");
        Folder(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_regular_file_is_read_up_to_the_limit_and_one_byte() {
    let folder = Folder::new("file");
    let path = folder.0.join("a");
    fs::write(&path, "0123456789").expect("a file");
    assert_eq!(
        read_regular(&path, 100).expect("a read"),
        Some(b"0123456789".to_vec())
    );
    assert_eq!(
        read_regular(&path, 4).expect("a read"),
        Some(b"01234".to_vec())
    );
    let missing = read_regular(&folder.0.join("b"), 4).expect_err("no file");
    assert_eq!(missing.kind(), io::ErrorKind::NotFound);
}

#[test]
fn a_link_a_folder_a_fifo_and_a_socket_are_not_read() {
    let folder = Folder::new("other");
    let file = folder.0.join("file");
    fs::write(&file, "text").expect("a file");
    let link = folder.0.join("link");
    symlink(&file, &link).expect("a link");
    let socket = folder.0.join("socket");
    let _listener = UnixListener::bind(&socket).expect("a socket");
    for path in [&link, &socket, &folder.0] {
        assert_eq!(read_regular(path, 100).expect("no error"), None, "{path:?}");
    }
}
