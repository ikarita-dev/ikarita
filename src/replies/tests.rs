use std::fs;
use std::time::Duration;

use super::*;
use crate::secret::Secret;

/// Files of three programs, the last ones the newest, and what stays with a
/// limit.
fn stays(most: u64) -> Vec<String> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    let name = format!("replies-{}-{number}", std::process::id());
    let common = std::env::temp_dir().join(name);
    let kept = KeptFiles::new(common.clone(), Some(Secret::from_bytes([1; 32])));
    let paths = ["old/js-00", "one/js-00", "now/js-00", "now/php-00"];
    for (path, age) in paths.iter().zip([4_u64, 3, 2, 1]) {
        fs::create_dir_all(&common).expect("a folder");
        let file = kept.file(&format!("{FOLDER}/{path}"));
        file.write(&[7; 1000], false).expect("a file");
        let opened = File::options()
            .write(true)
            .open(file.full())
            .expect("a file");
        let time = SystemTime::now() - Duration::from_secs(age * 100);
        opened.set_modified(time).expect("a time");
    }
    remove_old(&kept, "now", most);
    let there = |path: &&str| kept.file(&format!("{FOLDER}/{path}")).full().is_file();
    let found = paths.iter().filter(|path| there(path));
    let found = found.map(ToString::to_string).collect();
    fs::remove_dir_all(&common).expect("a delete");
    found
}

#[test]
fn two_programs_stay_and_one_limit_is_for_all_the_readers() {
    // Each file has 1000 bytes and the line of its code.
    assert_eq!(stays(MOST), ["one/js-00", "now/js-00", "now/php-00"]);
    assert_eq!(stays(3 * 1065), ["one/js-00", "now/js-00", "now/php-00"]);
    assert_eq!(stays(3 * 1065 - 1), ["now/js-00", "now/php-00"]);
    assert_eq!(stays(1065), ["now/php-00"]);
}
