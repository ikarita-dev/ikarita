//! The setup of the tests of the install script (30a, "Tests", 1): the
//! tools, the fake `uname` and `curl`, the fake release and the run.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use ikarita_model::NAME;
use sha2::{Digest, Sha256};

pub const VERSION: &str = "1.2.3-test.4";
pub const TARGETS: [&str; 4] = [
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
    "aarch64-unknown-linux-musl",
    "x86_64-unknown-linux-musl",
];
/// The tools of the script, besides the fake `uname` and `curl`.
const TOOLS: [&str; 15] = [
    "awk",
    "tar",
    "gzip",
    "mkdir",
    "mktemp",
    "cp",
    "chmod",
    "mv",
    "rm",
    "sed",
    "grep",
    "sha256sum",
    "shasum",
    "perl",
    "env",
];
static COUNTER: AtomicUsize = AtomicUsize::new(0);

pub fn upper() -> String {
    NAME.to_ascii_uppercase()
}

pub fn write_program(path: &Path, text: &str) {
    fs::write(path, text).expect("a program");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("its mode");
}

/// The path of a tool of the system, from the usual folders.
fn system_tool(name: &str) -> Option<PathBuf> {
    ["/usr/bin", "/bin", "/usr/sbin", "/sbin", "/usr/local/bin"]
        .iter()
        .map(|folder| Path::new(folder).join(name))
        .find(|path| path.is_file())
}

/// A temporary folder with the tools, the files of the fake release, a
/// home folder and the log of the fake programs.
pub struct Setup {
    folder: PathBuf,
    pub script: PathBuf,
}

impl Setup {
    /// The script with the site version `site`, and the four archives of
    /// `VERSION` whose binary prints `prints`.
    pub fn new(site: &str, prints: &str) -> Setup {
        let number = COUNTER.fetch_add(1, Ordering::SeqCst);
        let folder =
            std::env::temp_dir().join(format!("install-test-{}-{number}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        for sub in ["tools", "files", "home", "tmp", "pack"] {
            fs::create_dir_all(folder.join(sub)).expect("a test folder");
        }
        let folder = folder.canonicalize().expect("a real folder");
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("share-service/site/install.sh");
        let script = folder.join("install.sh");
        let text = fs::read_to_string(source)
            .expect("the script")
            .replace("{{NAME_UPPER}}", &upper())
            .replace("{{NAME}}", NAME)
            .replace("{{VERSION}}", site);
        fs::write(&script, text).expect("the script");
        let setup = Setup { folder, script };
        setup.tools(true, true);
        setup.release(prints);
        setup
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }

    /// The links to the tools, the fake `uname`, and the fake `curl`
    /// unless `curl` is false.
    pub fn tools(&self, curl: bool, sums: bool) {
        let tools = self.path("tools");
        let _ = fs::remove_dir_all(&tools);
        fs::create_dir_all(&tools).expect("the tools");
        for name in TOOLS {
            if !sums && (name == "sha256sum" || name == "shasum") {
                continue;
            }
            if let Some(path) = system_tool(name) {
                std::os::unix::fs::symlink(path, tools.join(name)).expect("a link");
            }
        }
        write_program(
            &tools.join("uname"),
            "#!/bin/sh\ncase \"$1\" in -s) echo \"$FAKE_SYSTEM\" ;; -m) echo \"$FAKE_CPU\" ;; esac\n",
        );
        if curl {
            write_program(
                &tools.join("curl"),
                "#!/bin/sh\nout=\nurl=\nwhile [ $# -gt 0 ]; do\n  case \"$1\" in\n    -o) out=$2; shift ;;\n    --proto | --retry) shift ;;\n    -*) ;;\n    *) url=$1 ;;\n  esac\n  shift\ndone\necho \"$url\" >> \"$FAKE_LOG\"\nfile=\"$FAKE_FILES/${url##*/}\"\nif [ ! -f \"$file\" ]; then echo 'curl: (22) The requested URL returned error: 404' >&2; exit 22; fi\ncp \"$file\" \"$out\"\n",
            );
        }
    }

    /// The four archives and `SHA256SUMS`.
    fn release(&self, prints: &str) {
        let pack = self.path("pack");
        let mark = format!("{NAME}-version: \\\"{VERSION}\\\"");
        write_program(
            &pack.join(NAME),
            &format!(
                "#!/bin/sh\ncase \"$1\" in\n  --version) echo '{NAME} {prints}' ;;\n  skill)\n    echo skill >> \"$FAKE_LOG\"\n    if [ -n \"${{FAKE_SKILL_FAILS:-}}\" ]; then echo '{NAME}: did not write SKILL.md: a different SKILL.md is there.' >&2; exit 2; fi\n    for at in .claude .agents; do\n      if [ $at = .agents ] || [ -d \"$HOME/$at\" ]; then\n        mkdir -p \"$HOME/$at/skills/{NAME}\"\n        echo \"{mark}\" > \"$HOME/$at/skills/{NAME}/SKILL.md\"\n      fi\n    done ;;\nesac\n"
            ),
        );
        fs::write(pack.join("LICENSE-MIT"), "licence\n").expect("a licence");
        let mut sums = String::new();
        for target in TARGETS {
            let archive = format!("{NAME}-{VERSION}-{target}.tar.gz");
            let made = Command::new("tar")
                .args(["-czf", &self.path("files").join(&archive).to_string_lossy()])
                .args(["-C", &pack.to_string_lossy(), NAME, "LICENSE-MIT"])
                .status()
                .expect("tar");
            assert!(made.success());
            let bytes = fs::read(self.path("files").join(&archive)).expect("the archive");
            let sum: String = Sha256::digest(&bytes)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            sums.push_str(&format!("{sum}  {archive}\n"));
        }
        fs::write(self.path("files/SHA256SUMS"), sums).expect("SHA256SUMS");
    }

    /// Runs the script with `sh` on the system and CPU, and the variables.
    pub fn run(&self, shell: &str, system: &str, cpu: &str, vars: &[(&str, &str)]) -> Output {
        let mut command = Command::new(shell);
        command
            .arg(&self.script)
            .env_clear()
            .env("PATH", self.path("tools"))
            .env("HOME", self.path("home"))
            .env("TMPDIR", self.path("tmp"))
            .env("SHELL", "/bin/zsh")
            .env("FAKE_SYSTEM", system)
            .env("FAKE_CPU", cpu)
            .env("FAKE_FILES", self.path("files"))
            .env("FAKE_LOG", self.path("log"));
        for (key, value) in vars {
            command.env(key, value);
        }
        command.output().expect("the script runs")
    }

    pub fn log(&self) -> Vec<String> {
        fs::read_to_string(self.path("log"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    pub fn binary(&self) -> PathBuf {
        self.path("home/.local/bin").join(NAME)
    }
}

impl Drop for Setup {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// `sh`, and `dash` when the system has it: the script is POSIX sh.
pub fn shells() -> Vec<&'static str> {
    let mut shells = vec!["/bin/sh"];
    if Path::new("/bin/dash").is_file() {
        shells.push("/bin/dash");
    }
    shells
}

pub fn address(file: &str) -> String {
    format!("https://github.com/{NAME}-dev/{NAME}/releases/download/v{VERSION}/{file}")
}
