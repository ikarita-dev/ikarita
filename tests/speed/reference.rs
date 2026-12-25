//! The fixed work (D802): it has no code of the tool, so it is slower only
//! on a slower machine. It is the kind of work of the tool: files, text,
//! ordered maps and the start of a process, in the debug build. Never
//! change it: the usual numbers of `languages.rs` and `pages.rs` count it.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

const FOLDER: &str = "IKARITA_TEST_FIXED_WORK";

/// The command that does the fixed work in the folder.
pub fn command(folder: &Path) -> Command {
    let mut command = Command::new(std::env::current_exe().expect("the test binary"));
    command
        .args(["--exact", "speed::reference::do_the_fixed_work"])
        .args(["--ignored", "--nocapture"])
        .env(FOLDER, folder);
    command
}

#[test]
#[ignore = "the speed tests start it"]
fn do_the_fixed_work() {
    let Some(folder) = std::env::var_os(FOLDER) else {
        return;
    };
    let mut names: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for n in 0..400_usize {
        let mut text = String::new();
        for line in 0..600 {
            let item = (n * 7 + line * 31) % 5_000;
            writeln!(text, "line {line} of file {n} uses item{item:05}").expect("a line");
        }
        let path = Path::new(&folder).join(format!("fixed-{n}.txt"));
        std::fs::write(&path, &text).expect("a file");
        let read = std::fs::read_to_string(&path).expect("the file");
        for (at, word) in read.split_whitespace().enumerate() {
            if word.starts_with("item") {
                names.entry(word.to_owned()).or_default().push(n + at);
            }
        }
    }
    let mut lists: Vec<(String, Vec<usize>)> = names.into_iter().collect();
    lists.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(&b.0)));
    println!("{} names", lists.len());
}
