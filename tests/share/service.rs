//! The share service in its local Workers runtime (16b, "The share
//! service"): `wrangler dev` in local mode, with a local bucket, on a port
//! of `localhost` that the runtime itself chooses, stopped at the end of
//! the test.
//!
//! No port is chosen before `wrangler dev` starts: `--port 0` and
//! `--inspector-port 0` let `workerd` bind each socket to a free port in
//! the same call, so that two services that start at the same time never
//! take the same port. The test reads the port of the service from the
//! line `Ready on http://127.0.0.1:<port>` of the log of wrangler.

use std::fs;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use super::http::Request;
pub use super::prepared::{OTHER_VERSION, VERSION};
use super::prepared::{prepared, service_folder, without_view};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// The most starts of one service when a socket is in use.
const TRIES: usize = 3;

/// The longest time that one start of a service can take.
const START_TIME: Duration = Duration::from_secs(90);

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

/// Why one start of a service failed.
enum Failure {
    /// A socket was in use: a new start can work.
    AddressInUse,
    /// Any other failure: a new start does not help.
    Other(String),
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
        let mut service = Service::configured(without_view(), &state, 0, &[]);
        service.own_state = Some(state);
        service
    }

    /// A service with its bucket in `state`, the time offset `offset`
    /// (`TEST_NOW_OFFSET`) and, when given, its `REPORT_ADDRESS`.
    pub fn with(state: &State, offset: i64, report: Option<&str>) -> Service {
        let vars: Vec<(&str, &str)> = report
            .map(|report| ("REPORT_ADDRESS", report))
            .into_iter()
            .collect();
        Service::with_vars(state, offset, &vars)
    }

    /// A service with its bucket in `state`, the time offset `offset` and
    /// the values of other variables (`--var <name>:<value>`).
    pub fn with_vars(state: &State, offset: i64, vars: &[(&str, &str)]) -> Service {
        Service::configured(&prepared().config, state, offset, vars)
    }

    /// Starts the service, and starts it again when a socket is in use
    /// (at most `TRIES` starts); the panic gives the log of each start.
    fn configured(config: &Path, state: &State, offset: i64, vars: &[(&str, &str)]) -> Service {
        let mut logs = String::new();
        for _ in 0..TRIES {
            let mut service = Service::spawn(config, state, offset, vars);
            let failure = match service.wait_ready() {
                Ok(()) => return service,
                Err(failure) => failure,
            };
            let log = fs::read_to_string(&service.log).unwrap_or_default();
            drop(service);
            if let Failure::Other(why) = failure {
                panic!("wrangler dev did not start: {why}:\n{logs}{log}");
            }
            logs.push_str(&log);
            logs.push_str("\n---- (address in use: a new start) ----\n");
        }
        panic!("wrangler dev did not start in {TRIES} starts:\n{logs}");
    }

    /// Starts `wrangler dev`; it writes its output to a new log in `state`.
    fn spawn(config: &Path, state: &State, offset: i64, vars: &[(&str, &str)]) -> Service {
        let number = COUNTER.fetch_add(1, Ordering::SeqCst);
        let log = state.path().join(format!("wrangler-{number}.log"));
        let mut args: Vec<String> = [
            "dev",
            "--config",
            &config.to_string_lossy(),
            "--env",
            "test",
            "--ip",
            "127.0.0.1",
            "--port",
            "0",
            "--inspector-port",
            "0",
            "--persist-to",
            &state.path().to_string_lossy(),
        ]
        .iter()
        .map(|arg| (*arg).to_owned())
        .collect();
        args.extend(["--var".to_owned(), format!("TEST_NOW_OFFSET:{offset}")]);
        for (name, value) in vars {
            args.extend(["--var".to_owned(), format!("{name}:{value}")]);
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
        Service {
            child,
            port: 0,
            log,
            own_state: None,
        }
    }

    /// Waits until the service serves its assets; stops early when wrangler
    /// reports a socket in use or stops.
    fn wait_ready(&mut self) -> Result<(), Failure> {
        let start = Instant::now();
        while start.elapsed() < START_TIME {
            let log = fs::read_to_string(&self.log).unwrap_or_default();
            if log.contains("Address already in use") {
                return Err(Failure::AddressInUse);
            }
            if let Ok(Some(status)) = self.child.try_wait() {
                return Err(Failure::Other(format!("wrangler stopped ({status})")));
            }
            if self.port == 0 {
                self.port = ready_port(&log).unwrap_or(0);
            }
            if self.port != 0 && std::net::TcpStream::connect(("127.0.0.1", self.port)).is_ok() {
                // The first request also waits for the Worker to load.
                let answer = Request::new("GET", "/site/site.css").send(self.port);
                if answer.status == 200 {
                    return Ok(());
                }
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        Err(Failure::Other(format!(
            "not ready in {} s",
            START_TIME.as_secs()
        )))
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

/// The port in the line `Ready on http://127.0.0.1:<port>` of the log.
fn ready_port(log: &str) -> Option<u16> {
    const READY: &str = "Ready on http://127.0.0.1:";
    let rest = &log[log.find(READY)? + READY.len()..];
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    rest[..end].parse().ok().filter(|port| *port != 0)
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
