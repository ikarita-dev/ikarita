//! The `PATH` of the tests with no `ikarita` installed on the computer
//! (16b): a test runs only the binary that it chose. It also has a stand-in
//! for the program that opens the browser.

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::OnceLock;

use ikarita_model::NAME;

/// The `PATH` of the process with no `ikarita`: each folder that holds a
/// file or a link named `ikarita` (or `ikarita.exe`) is replaced by a
/// folder of links to each of its other entries, so its `cargo` or `git`
/// stays. The tests never run an `ikarita` that is installed on the
/// computer (for example 0.1.0-alpha.1 in `~/.cargo/bin`), so "no
/// `ikarita` on the `PATH`" is true on each computer, and a hook finds
/// only the binary that the test chose.
pub fn path_without_tool() -> OsString {
    static PATH: OnceLock<OsString> = OnceLock::new();
    PATH.get_or_init(|| {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let names = [OsString::from(NAME), OsString::from(format!("{NAME}.exe"))];
        let has_tool = |folder: &Path| {
            names
                .iter()
                .any(|name| fs::symlink_metadata(folder.join(name)).is_ok())
        };
        let mirrors =
            std::env::temp_dir().join(format!("commands-test-{}-path", std::process::id()));
        let folders = std::env::split_paths(&path)
            .enumerate()
            .map(|(index, folder)| {
                if !has_tool(&folder) {
                    return folder;
                }
                let mirror = mirrors.join(index.to_string());
                fs::create_dir_all(&mirror).expect("a folder");
                for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
                    if !names.contains(&entry.file_name()) {
                        let _ = std::os::unix::fs::symlink(
                            entry.path(),
                            mirror.join(entry.file_name()),
                        );
                    }
                }
                mirror
            });
        // No test opens the browser of the person who runs it.
        let no_browser = mirrors.join("no-browser");
        fs::create_dir_all(&no_browser).expect("a folder");
        for program in ["open", "xdg-open"] {
            let path = no_browser.join(program);
            fs::write(&path, "#!/bin/sh\n# A stand-in for the browser.\nexit 1\n")
                .expect("a stand-in");
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("a mode");
        }
        let all = std::iter::once(no_browser.clone()).chain(folders);
        std::env::join_paths(all.collect::<Vec<_>>()).expect("a PATH")
    })
    .clone()
}
