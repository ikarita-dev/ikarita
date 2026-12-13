//! Signals during `map` (10a, "No partial map"; 03e): after `SIGTERM` at
//! any moment, the folder is the old map or the new map, never a mix, no
//! temporary file stays, and no child of the tool runs on.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::harness::{TestRepo, files};

/// The number of runs with a signal at a random moment.
const RUNS: usize = 100;

fn terminate(pid: u32) {
    let status = Command::new("/bin/kill")
        .args(["-TERM", &pid.to_string()])
        .status()
        .expect("kill runs");
    assert!(status.success() || status.code() == Some(1));
}

/// Each `.rs` file of the repository with each doc line changed, so that
/// most pages of the map change.
fn change_each_description(repo: &TestRepo) {
    for (path, bytes) in repo.all_files() {
        if path.ends_with(".rs") && !path.starts_with(".git/") {
            let text = String::from_utf8_lossy(&bytes).replace("//! ", "//! Now: ");
            repo.write(&path, &text);
        }
    }
}

/// A small random number generator, seeded by the clock.
struct Random(u64);

impl Random {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % limit.max(1)
    }
}

fn restore(repo: &TestRepo, old: &BTreeMap<String, Vec<u8>>) {
    let folder = repo.root.join("docs/ikarita");
    fs::remove_dir_all(&folder).expect("a removal");
    for (path, bytes) in old {
        repo.write_bytes(&format!("docs/ikarita/{path}"), bytes);
    }
}

#[test]
fn a_signal_at_any_moment_leaves_the_old_or_the_new_map() {
    let repo = TestRepo::with_example("example-fleet");
    assert_eq!(repo.run(&["map"]).code, Some(0));
    let old = repo.map_folder();
    change_each_description(&repo);
    let started = Instant::now();
    assert_eq!(repo.run(&["map"]).code, Some(0));
    let took = started.elapsed();
    let new = repo.map_folder();
    assert_ne!(old, new);
    let longest = u64::try_from(took.as_micros()).unwrap_or(u64::MAX).max(1) * 3 / 2;
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |since| u64::from(since.subsec_nanos()));
    let mut random = Random(seed);
    let (mut stopped, mut finished) = (0, 0);
    for run in 0..RUNS {
        restore(&repo, &old);
        let mut child = repo
            .command(&["map"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("the binary starts");
        std::thread::sleep(Duration::from_micros(random.below(longest)));
        terminate(child.id());
        let status = child.wait().expect("a wait");
        // Before the tool sets its handler, the signal stops it at once.
        match (status.code(), status.signal()) {
            (Some(0), _) => finished += 1,
            (Some(143), _) | (None, Some(15)) => stopped += 1,
            other => panic!("run {run}: exit {other:?}"),
        }
        let now = repo.map_folder();
        assert!(now == old || now == new, "run {run}: a mix of two maps");
        assert!(
            !files(&repo.root.join("docs"))
                .keys()
                .any(|path| path.contains(".ikarita-")),
            "run {run}: a temporary file stays"
        );
    }
    eprintln!(
        "note: {stopped} runs stopped by the signal, {finished} finished; a map took {took:?}"
    );
}

#[test]
fn a_signal_stops_each_child_of_the_tool() {
    let repo = TestRepo::with_example("rust-one-crate");
    let bin = repo.folder().join("tmp/slow-bin");
    fs::create_dir_all(&bin).expect("a folder");
    let pid_file = repo.folder().join("tmp/cargo.pid");
    let text = bin.join("cargo.text");
    fs::write(
        &text,
        format!(
            "#!/bin/sh\necho $$ > '{}'\nexec /bin/sleep 30\n",
            pid_file.display()
        ),
    )
    .expect("a script");
    let status = Command::new("/bin/cp")
        .arg(&text)
        .arg(bin.join("cargo"))
        .status()
        .expect("cp runs");
    assert!(status.success());
    fs::set_permissions(bin.join("cargo"), fs::Permissions::from_mode(0o755)).expect("a mode");
    let mut path = bin.into_os_string();
    path.push(":");
    path.push(std::env::var_os("PATH").unwrap_or_default());
    let mut child = repo
        .command(&["map"])
        .env("PATH", &path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the binary starts");
    let start = Instant::now();
    let pid = loop {
        if let Ok(text) = fs::read_to_string(&pid_file)
            && let Ok(pid) = text.trim().parse::<u32>()
        {
            break pid;
        }
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "cargo did not start"
        );
        std::thread::sleep(Duration::from_millis(10));
    };
    terminate(child.id());
    assert_eq!(child.wait().expect("a wait").code(), Some(143));
    let start = Instant::now();
    loop {
        let alive = Command::new("/bin/kill")
            .args(["-0", &pid.to_string()])
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
        if !alive {
            break;
        }
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "the child of the tool runs on"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}
