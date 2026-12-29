//! The programs of the repository that start an app of FastAPI (33k, D1140):
//! a call of uvicorn or of hypercorn, and a command in a Dockerfile, a
//! Compose file, a `Procfile` or a script.

use super::code::Id;
use super::outline::Ex;
use super::ways::Ways;
use crate::paths::{file_name, folder_of, in_folder, upward};

/// The commands that start an app: `uvicorn web.main:app`.
const COMMANDS: [&str; 3] = ["uvicorn", "gunicorn", "hypercorn"];

/// The files that `fastapi run` starts with no name.
const DEFAULTS: [&str; 6] = [
    "main.py",
    "app.py",
    "api.py",
    "app/main.py",
    "app/app.py",
    "app/api.py",
];

/// What a command starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Start {
    /// `web.main:app`: the module and the name.
    Item(String, String),
    /// `fastapi run web/main.py`.
    File(String),
    /// `fastapi run`.
    Default,
}

/// True for a file that can start a program with a command.
pub(super) fn is_program(path: &str) -> bool {
    let name = file_name(path);
    let ending = name.rsplit_once('.').map_or("", |own| own.1);
    name.starts_with("Dockerfile")
        || ending == "Dockerfile"
        || ending == "dockerfile"
        || name.starts_with("Procfile")
        || matches!(name, "Makefile" | "justfile" | "package.json")
        || matches!(ending, "sh" | "service")
        || (name.contains("compose") && matches!(ending, "yml" | "yaml"))
}

/// `web.main:app` or `web.main:create_app()`.
fn item(word: &str) -> Option<Start> {
    let (module, name) = word.split_once(':')?;
    let name = name.split('(').next()?;
    let is_name = |own: &str| {
        !own.is_empty()
            && own.chars().all(|c| c.is_alphanumeric() || c == '_')
            && !own.starts_with(|c: char| c.is_ascii_digit())
    };
    (is_name(name) && module.split('.').all(is_name))
        .then(|| Start::Item(module.to_owned(), name.to_owned()))
}

/// What the commands of a file start.
pub(super) fn commands(text: &str) -> Vec<Start> {
    let mut found = Vec::new();
    let text = text.replace("\\\n", " ");
    for line in text.lines() {
        let line = line.trim_start();
        if line.starts_with('#') {
            continue;
        }
        let is_end = |c: char| c.is_whitespace() || "\"'`,[]&|;".contains(c);
        let words: Vec<&str> = line.split(is_end).filter(|own| !own.is_empty()).collect();
        for (at, word) in words.iter().enumerate() {
            let command = word.rsplit('/').next().unwrap_or(word);
            let rest = &words[at + 1..];
            if COMMANDS.contains(&command) {
                found.extend(rest.iter().find_map(|word| item(word)));
            } else if command == "fastapi" && matches!(rest.first(), Some(&"run" | &"dev")) {
                let file = rest.iter().find(|word| word.ends_with(".py"));
                found.push(file.map_or(Start::Default, |file| {
                    Start::File(file.trim_start_matches("./").to_owned())
                }));
            }
        }
    }
    found
}

impl Ways<'_, '_> {
    /// The files of each program, from the one that starts an app to the one
    /// that makes it.
    pub(super) fn started(
        &self,
        files: &[String],
        read: &dyn Fn(&str) -> Option<String>,
    ) -> Vec<Vec<usize>> {
        let mut found = Vec::new();
        for (name, scope, call) in &self.calls.lib {
            let is_start = matches!(name.as_str(), "uvicorn.run" | "uvicorn.Config")
                || (name.starts_with("hypercorn.") && name.ends_with(".serve"));
            let Some(app) = call.at(0, "app").filter(|_| is_start) else {
                continue;
            };
            if let Ex::Text(text, _) = app {
                let Some(Start::Item(module, name)) = item(text) else {
                    continue;
                };
                let path = self.code.paths[scope.file];
                let spot = self.code.look.absolute(path, &format!("{module}.{name}"));
                let spot = spot.and_then(|spot| Some((self.code.file(&spot.path)?, spot.name?)));
                match spot {
                    Some((file, name)) => found.extend(self.named(file, &name)),
                    None => found.extend(self.command(path, &Start::Item(module, name))),
                }
            } else if let Some(mut own) = self.chain(app, *scope, 0) {
                if own.first() != Some(&scope.file) {
                    own.insert(0, scope.file);
                }
                found.push(own);
            }
        }
        for path in files.iter().filter(|path| is_program(path)) {
            for start in read(path).map_or_else(Vec::new, |text| commands(&text)) {
                found.extend(self.command(path, &start));
            }
        }
        found
    }

    /// The app with this name at the top of a file.
    fn named(&self, file: usize, name: &str) -> Option<Vec<usize>> {
        let value = self.code.of_file(file, name, 0)?;
        let mut files = self.chain_of(&value, Id { file, at: 0 }, 0)?;
        if files.first() != Some(&file) {
            files.insert(0, file);
        }
        Some(files)
    }

    /// The apps that a command in a file starts.
    fn command(&self, from: &str, start: &Start) -> Vec<Vec<usize>> {
        let (inside, names) = match start {
            Start::Item(module, name) => {
                let path = module.replace('.', "/");
                let files = vec![format!("{path}.py"), format!("{path}/__init__.py")];
                (files, vec![name.as_str()])
            }
            Start::File(path) => (vec![path.clone()], vec!["app", "api"]),
            Start::Default => (
                DEFAULTS.iter().map(|own| (*own).to_owned()).collect(),
                vec!["app", "api"],
            ),
        };
        let starts = |file: usize| names.iter().find_map(|name| self.named(file, name));
        // The nearest folder above the command wins, then its `src`.
        for folder in upward(folder_of(from)) {
            for own in [folder.to_owned(), in_folder(folder, "src")] {
                let mut files = inside.iter().filter_map(|path| {
                    let file = self.code.file(&in_folder(&own, path))?;
                    starts(file)
                });
                if let Some(found) = files.next() {
                    return vec![found];
                }
            }
        }
        // A Compose file starts the same command in more than one service.
        let is_end = |path: &str| {
            let mut inside = inside.iter();
            inside.any(|own| {
                path.strip_suffix(own.as_str())
                    .is_some_and(|rest| rest.is_empty() || rest.ends_with('/'))
            })
        };
        let files = self.code.paths.iter().enumerate();
        let files = files.filter(|(_, path)| is_end(path));
        files.filter_map(|(file, _)| starts(file)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(module: &str, name: &str) -> Start {
        Start::Item(module.to_owned(), name.to_owned())
    }

    #[test]
    fn each_command_says_what_it_starts() {
        let docker = "FROM python\n# CMD uvicorn old:app\nCMD [\"uvicorn\", \"web.main:app\", \"--host\", \"0.0.0.0\"]\n";
        assert_eq!(commands(docker), [app("web.main", "app")]);
        let script = "exec gunicorn -k uvicorn.workers.UvicornWorker \\\n  -b 0.0.0.0:80 'shop:create_app()'\n";
        assert_eq!(commands(script), [app("shop", "create_app")]);
        let compose = "    command: python -m uvicorn app.main:app --reload\n    command: fastapi run ./app/main.py\n    command: fastapi run\n";
        assert_eq!(
            commands(compose),
            [
                app("app.main", "app"),
                Start::File("app/main.py".to_owned()),
                Start::Default
            ]
        );
        assert!(commands("RUN pip install uvicorn fastapi\n").is_empty());
    }

    #[test]
    fn a_file_of_a_program_by_its_name() {
        for path in [
            "Dockerfile",
            "a/Dockerfile.dev",
            "docker-compose.yml",
            "run.sh",
            "Procfile",
        ] {
            assert!(is_program(path), "{path}");
        }
        assert!(!is_program("README.md"));
        assert!(!is_program("deploy.yml"));
    }
}
