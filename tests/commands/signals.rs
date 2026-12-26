//! Signals during `map` (10a, "No partial map"; 03e): after `SIGTERM` at
//! any moment, the folder is the old map or the new map, never a mix, no
//! temporary file stays, and no child of the tool runs on.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::executable::write_executable;
use super::harness::{TestRepo, files};

/// The number of runs with a signal at a random moment.
const RUNS: usize = 100;

/// The number of copies of the example; each has `RUNS / COPIES` runs, in a
/// thread of its own.
const COPIES: usize = 4;

/// The number of full maps that give the time of one map. The shortest
/// counts, also of the runs that end before the signal: a map that other
/// tests slow down would make the range of the moments too long, and most
/// runs would then end before the signal.
const MEASURES: usize = 3;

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

/// One full `map` from its start to its end.
fn time_one_map(repo: &TestRepo) -> Duration {
    let started = Instant::now();
    assert_eq!(repo.run(&["map"]).code, Some(0));
    started.elapsed()
}

/// Waits for the end of the child, but sends `SIGTERM` when `moment` comes
/// first. A child that ends before the moment is not waited for until the
/// moment: a signal after the end changes nothing.
fn signal_at(child: &mut Child, started: Instant, moment: Duration) -> ExitStatus {
    let deadline = started + moment;
    loop {
        if let Some(status) = child.try_wait().expect("a wait") {
            return status;
        }
        let now = Instant::now();
        if now >= deadline {
            terminate(child.id());
            return child.wait().expect("a wait");
        }
        std::thread::sleep((deadline - now).min(Duration::from_millis(1)));
    }
}

fn restore(repo: &TestRepo, old: &BTreeMap<String, Vec<u8>>) {
    let folder = repo.root.join("docs/ikarita");
    fs::remove_dir_all(&folder).expect("a removal");
    for (path, bytes) in old {
        repo.write_bytes(&format!("docs/ikarita/{path}"), bytes);
    }
}

/// What the runs of one repository give: the runs that the signal
/// stopped, the runs that finished, and the shortest map.
struct Runs {
    stopped: usize,
    finished: usize,
    took: Duration,
}

/// `runs` maps of a new copy of the example, each with a signal at a
/// random moment.
fn signal_runs(runs: usize, seed: u64) -> Runs {
    let repo = TestRepo::with_example("example-fleet");
    assert_eq!(repo.run(&["map"]).code, Some(0));
    let old = repo.map_folder();
    change_each_description(&repo);
    let mut took = time_one_map(&repo);
    let new = repo.map_folder();
    for _ in 1..MEASURES {
        restore(&repo, &old);
        took = took.min(time_one_map(&repo));
        assert_eq!(repo.map_folder(), new);
    }
    assert_ne!(old, new);
    let mut random = Random(seed);
    let (mut stopped, mut finished) = (0, 0);
    for run in 0..runs {
        restore(&repo, &old);
        let started = Instant::now();
        let mut child = repo
            .command(&["map"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("the binary starts");
        // Twice the shortest map: a map slower than the shortest still
        // gets a signal near its end.
        let longest = u64::try_from(took.as_micros()).unwrap_or(u64::MAX).max(1) * 2;
        let moment = Duration::from_micros(random.below(longest));
        let status = signal_at(&mut child, started, moment);
        // Before the tool sets its handler, the signal stops it at once.
        match (status.code(), status.signal()) {
            (Some(0), _) => {
                // A full map in this run: a shorter one makes the range of
                // the next moments shorter.
                took = took.min(started.elapsed());
                finished += 1;
            }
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
    Runs {
        stopped,
        finished,
        took,
    }
}

#[test]
fn a_signal_at_any_moment_leaves_the_old_or_the_new_map() {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |since| u64::from(since.subsec_nanos()));
    // The runs are independent: each copy of the example has its runs in
    // its own thread, so that the runs use more than one processor.
    let all: Vec<Runs> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..COPIES)
            .map(|copy| scope.spawn(move || signal_runs(RUNS / COPIES, seed + copy as u64)))
            .collect();
        threads
            .into_iter()
            .map(|thread| thread.join().expect("the runs of a copy pass"))
            .collect()
    });
    let stopped: usize = all.iter().map(|runs| runs.stopped).sum();
    let finished: usize = all.iter().map(|runs| runs.finished).sum();
    assert_eq!(stopped + finished, RUNS);
    let took = all.iter().map(|runs| runs.took).min().unwrap_or_default();
    eprintln!(
        "note: {stopped} runs stopped by the signal, {finished} finished; a map took {took:?}"
    );
}

#[test]
fn a_signal_stops_each_child_of_the_tool() {
    a_signal_stops_go("exec /bin/sleep 30");
}

/// The tool waits in another way for a child with no output any more.
#[test]
fn a_signal_stops_a_child_that_closed_its_output() {
    a_signal_stops_go("exec /bin/sleep 30 >&- 2>&-");
}

/// `map` with a `go` that ends in `last`: a signal stops both.
fn a_signal_stops_go(last: &str) {
    let repo = TestRepo::with_example("go-root-module");
    let bin = repo.folder().join("tmp/slow-bin");
    fs::create_dir_all(&bin).expect("a folder");
    let pid_file = repo.folder().join("tmp/go.pid");
    write_executable(
        &bin.join("go"),
        format!("#!/bin/sh\necho $$ > '{}'\n{last}\n", pid_file.display()),
    );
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
            "go did not start"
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
