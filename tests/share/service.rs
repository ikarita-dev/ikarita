//! The share service in its local Workers runtime (16b, "The share
//! service"): `wrangler dev` in local mode, with a local bucket, on a free
//! port of `localhost`, stopped at the end of the test.
//!
//! The Worker is built one time with `worker-build --release`. The assets
//! are made by `cargo xtask view <version> --out <folder>` in a temporary
//! folder, with a copy of the view under a second version, so that no
//! test writes into the repository. The configuration is the
//! `wrangler.toml` of the service with three changes for the tests: `main`
//! names the built Worker, the assets are the temporary folder, and there
//! is no build command, so that two services can start at the same time.

use std::fs;
use std::net::TcpListener;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use super::http::Request;

/// The version of this build: the view in `v/<VERSION>/`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// A second version with a view: a copy of the view of this build (14b,
/// "Tests", 5: a share of each version in `assets/v/` opens).
pub const OTHER_VERSION: &str = "0.0.0-test";

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn service_folder() -> PathBuf {
    root().join("share-service")
}

/// Runs a program to its end, or fails the test with its output.
fn run(program: &str, args: &[&str], folder: &Path) {
    let output = Command::new(program)
        .args(args)
        .current_dir(folder)
        .output()
        .unwrap_or_else(|error| panic!("{program} cannot start: {error}"));
    assert!(
        output.status.success(),
        "{program} {args:?} failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// The prepared files: the built Worker, the assets and the configuration
/// of the tests, made one time for each run of the tests.
struct Prepared {
    config: PathBuf,
    assets: PathBuf,
}

fn prepared() -> &'static Prepared {
    static PREPARED: OnceLock<Prepared> = OnceLock::new();
    PREPARED.get_or_init(|| {
        let wrangler = service_folder().join("node_modules/.bin/wrangler");
        assert!(
            wrangler.exists(),
            "no wrangler at {}: run \"npm ci\" in share-service/",
            wrangler.display()
        );
        run("worker-build", &["--release"], &service_folder());
        // In the target folder: a new run writes the same folder again.
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("share-tests");
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder");
        let folder = folder.canonicalize().expect("a real folder");
        let assets = folder.join("assets");
        let out = assets.to_string_lossy().into_owned();
        run(
            "cargo",
            &[
                "run",
                "--locked",
                "-q",
                "--package",
                "xtask",
                "--",
                "view",
                VERSION,
                "--out",
                &out,
            ],
            &root(),
        );
        let other = assets.join("v").join(OTHER_VERSION);
        fs::create_dir_all(&other).expect("a folder");
        for entry in fs::read_dir(assets.join("v").join(VERSION)).expect("the view") {
            let entry = entry.expect("a file");
            fs::copy(entry.path(), other.join(entry.file_name())).expect("a copy");
        }
        let config = folder.join("wrangler.toml");
        fs::write(&config, test_config(&assets)).expect("the configuration");
        Prepared { config, assets }
    })
}

/// The configuration of a service whose assets have no view of this
/// version: `share` of this build gets `422` (14c, "Tests", 3).
fn without_view() -> &'static Path {
    static CONFIG: OnceLock<PathBuf> = OnceLock::new();
    CONFIG.get_or_init(|| {
        let assets = &prepared().assets;
        let folder = assets.parent().expect("a folder").join("without-view");
        let _ = fs::remove_dir_all(&folder);
        copy_folder(assets, &folder.join("assets"));
        fs::remove_dir_all(folder.join("assets/v").join(VERSION)).expect("the view");
        let config = folder.join("wrangler.toml");
        fs::write(&config, test_config(&folder.join("assets"))).expect("the configuration");
        config
    })
}

fn copy_folder(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("a folder");
    for entry in fs::read_dir(from).expect("a folder") {
        let entry = entry.expect("an entry");
        if entry.file_type().expect("a type").is_dir() {
            copy_folder(&entry.path(), &to.join(entry.file_name()));
        } else {
            fs::copy(entry.path(), to.join(entry.file_name())).expect("a copy");
        }
    }
}

/// The `wrangler.toml` of the service for the tests.
fn test_config(assets: &Path) -> String {
    let real = fs::read_to_string(service_folder().join("wrangler.toml")).expect("wrangler.toml");
    let main = service_folder().join("build/worker/shim.mjs");
    let mut lines = Vec::new();
    let mut in_build = false;
    for line in real.lines() {
        if line.starts_with('[') {
            in_build = line == "[build]";
        }
        if in_build {
            continue;
        }
        if line.starts_with("main = ") {
            lines.push(format!("main = {:?}", main.to_string_lossy()));
        } else if line.starts_with("directory = ") {
            lines.push(format!("directory = {:?}", assets.to_string_lossy()));
        } else {
            lines.push(line.to_owned());
        }
    }
    assert!(!lines.iter().any(|line| line.starts_with("command = ")));
    format!("{}\n", lines.join("\n"))
}

/// A free port of `localhost`.
fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .map(|address| address.port())
        .expect("a free port")
}

/// The folder of the local bucket of one or more services; it is removed
/// when the test drops it.
pub struct State(PathBuf);

impl State {
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for State {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A new folder for the local bucket of one or more services.
pub fn new_state() -> State {
    let number = COUNTER.fetch_add(1, Ordering::SeqCst);
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("share-state-{}-{number}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("a folder");
    State(folder)
}

/// One running service.
pub struct Service {
    child: Child,
    pub port: u16,
    log: PathBuf,
    /// The bucket of `start`, removed after the service stops.
    own_state: Option<State>,
}

impl Service {
    /// A service with the offset 0 and a new bucket.
    pub fn start() -> Service {
        let state = new_state();
        let mut service = Service::with(&state, 0, None);
        service.own_state = Some(state);
        service
    }

    /// A service with no view of this version, and a new bucket.
    pub fn without_view() -> Service {
        let state = new_state();
        let mut service = Service::configured(without_view(), &state, 0, None);
        service.own_state = Some(state);
        service
    }

    /// A service with its bucket in `state`, the time offset `offset`
    /// (`TEST_NOW_OFFSET`) and, when given, its `REPORT_ADDRESS`.
    pub fn with(state: &State, offset: i64, report: Option<&str>) -> Service {
        Service::configured(&prepared().config, state, offset, report)
    }

    fn configured(config: &Path, state: &State, offset: i64, report: Option<&str>) -> Service {
        let state = state.path();
        let port = free_port();
        let log = state.join(format!("wrangler-{port}.log"));
        let mut args: Vec<String> = [
            "dev",
            "--config",
            &config.to_string_lossy(),
            "--env",
            "test",
            "--ip",
            "127.0.0.1",
        ]
        .iter()
        .map(|arg| (*arg).to_owned())
        .collect();
        args.extend(["--port".to_owned(), port.to_string()]);
        args.extend(["--inspector-port".to_owned(), free_port().to_string()]);
        args.extend([
            "--persist-to".to_owned(),
            state.to_string_lossy().into_owned(),
        ]);
        args.extend(["--var".to_owned(), format!("TEST_NOW_OFFSET:{offset}")]);
        if let Some(report) = report {
            args.extend(["--var".to_owned(), format!("REPORT_ADDRESS:{report}")]);
        }
        let output = fs::File::create(&log).expect("the log of wrangler");
        let child = Command::new(service_folder().join("node_modules/.bin/wrangler"))
            .args(&args)
            .current_dir(config.parent().expect("a folder"))
            .env("WRANGLER_SEND_METRICS", "false")
            .env("WRANGLER_HIDE_BANNER", "true")
            .env("CI", "true")
            .stdin(Stdio::null())
            .stdout(output.try_clone().expect("the log"))
            .stderr(output)
            .process_group(0)
            .spawn()
            .expect("wrangler dev starts");
        let service = Service {
            child,
            port,
            log,
            own_state: None,
        };
        service.wait_ready();
        service
    }

    fn wait_ready(&self) {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(90) {
            if std::net::TcpStream::connect(("127.0.0.1", self.port)).is_ok() {
                // The first request also waits for the Worker to load.
                let answer = Request::new("GET", "/site/site.css").send(self.port);
                if answer.status == 200 {
                    return;
                }
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        panic!(
            "wrangler dev did not start:\n{}",
            fs::read_to_string(&self.log).unwrap_or_default()
        );
    }

    /// The origin of the service.
    pub fn origin(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// The assets that the service serves.
    pub fn assets() -> &'static Path {
        &prepared().assets
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        // wrangler starts workerd: the whole process group stops.
        let group = format!("-{}", self.child.id());
        let _ = Command::new("kill").args(["-TERM", "--", &group]).status();
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(10) {
            if let Ok(Some(_)) = self.child.try_wait() {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = Command::new("kill").args(["-KILL", "--", &group]).status();
        let _ = self.child.wait();
        // The bucket goes after the service (`own_state` drops last).
    }
}
