use tree_sitter::Node;

use super::path::{FilePath, path};
use super::walk::Walk;
use super::{Import, Made, Named, Served, arguments, bare, fixed_text, line_of, text};

/// What a call with this full name makes (32a, "The word").
fn made(full: &str) -> Option<Made> {
    let (module, name) = full.rsplit_once('.')?;
    let root = module.split('.').next()?;
    Some(match (root, name) {
        ("fastapi", "FastAPI") => Made::FastApi,
        ("fastapi", "APIRouter") => Made::Router,
        ("flask", "Flask") => Made::Flask,
        ("flask", "Blueprint") => Made::Blueprint,
        ("mcp" | "fastmcp", "FastMCP" | "MCPServer") => Made::McpServer,
        ("airflow", "DAG" | "dag") => Made::Airflow,
        _ => return None,
    })
}

const GRADIO: [&str; 4] = [
    "gradio.Blocks",
    "gradio.Interface",
    "gradio.ChatInterface",
    "gradio.TabbedInterface",
];

impl Walk<'_> {
    /// What a class of the file is, for `class App(Flask)` and `App()`.
    pub(super) fn made_class(&mut self, node: Node<'_>) {
        let Some(name) = node.child_by_field_name("name") else {
            return;
        };
        let bases = node.child_by_field_name("superclasses");
        for base in bases.map(super::children).unwrap_or_default() {
            if let Some(made) = self
                .names
                .full(base, self.source)
                .and_then(|full| made(&full))
            {
                self.subclasses
                    .insert(text(name, self.source).to_owned(), made);
            }
        }
    }

    pub(super) fn call(&mut self, node: Node<'_>, above: &[&'static str]) {
        let Some(function) = node.child_by_field_name("function") else {
            return;
        };
        if let Some(word) = super::databases::of_call(node, self.source, &self.names) {
            self.file.engines.push(word);
        }
        for found in super::refs::of_call(node, self.source, &self.names) {
            if !self.full() {
                self.file.refs.push(found);
            }
        }
        let full = self.names.full(function, self.source).unwrap_or_default();
        let last = match function.kind() {
            "attribute" => function
                .child_by_field_name("attribute")
                .map_or("", |name| text(name, self.source)),
            _ => full.rsplit('.').next().unwrap_or_default(),
        }
        .to_owned();
        if let Some(made) = made(&full).or_else(|| self.subclasses.get(&full).copied()) {
            self.file.made.insert(made);
            self.of_app(node, made);
        }
        self.act(node, &last, above);
        if above.last() != Some(&"decorator") {
            let in_loop = above.contains(&"for_statement");
            let name = if full.is_empty() { &last } else { &full };
            self.job(node, name, None, in_loop);
        }
        self.gradio |= GRADIO.contains(&full.as_str());
        self.launch |= last == "launch";
        match last.as_str() {
            "import_module" | "__import__"
                if matches!(full.as_str(), "importlib.import_module" | "__import__") =>
            {
                self.dynamic_import(node);
            }
            // `uvicorn.run(app, port=8000)`, `app.run(port=5000)` of Flask.
            "run" if full == "uvicorn.run" || self.file.made.contains(&Made::Flask) => {
                let port = arguments(node, self.source).of(&["port"]);
                let port = port.and_then(|port| text(port, self.source).parse::<u16>().ok());
                self.file.ports.extend(port);
            }
            "mount" => self.mount(node),
            "client" | "resource" if self.aws => {
                let service = arguments(node, self.source)
                    .at(0, &["service_name"])
                    .and_then(|node| fixed_text(node, self.source));
                if let Some(service) = service {
                    self.file.aws.push((service, line_of(node)));
                }
            }
            "from_pretrained" => {
                let name = arguments(node, self.source)
                    .at(0, &["pretrained_model_name_or_path"])
                    .and_then(|node| fixed_text(node, self.source));
                let of_hub = name.is_some_and(|name| {
                    !name.is_empty()
                        && !name.starts_with(['.', '/', '~'])
                        && name.matches('/').count() <= 1
                });
                if of_hub {
                    self.file.pretrained.get_or_insert(line_of(node));
                }
            }
            "setdefault" if full == "os.environ.setdefault" => {
                let given = arguments(node, self.source);
                let fixed = |at: usize| {
                    given
                        .plain
                        .get(at)
                        .and_then(|node| fixed_text(*node, self.source))
                };
                if fixed(0).as_deref() == Some("DJANGO_SETTINGS_MODULE") {
                    self.file.settings_module = fixed(1);
                }
            }
            "setup" if matches!(full.as_str(), "setuptools.setup" | "distutils.core.setup") => {
                self.file.setup = Some(super::setup::setup(node, self.source, &self.lists));
            }
            _ => {}
        }
    }

    fn dynamic_import(&mut self, node: Node<'_>) {
        let name = arguments(node, self.source)
            .at(0, &["name"])
            .and_then(|node| fixed_text(node, self.source));
        let Some(name) = name.filter(|name| !name.is_empty()) else {
            self.file.dynamic.get_or_insert(line_of(node));
            return;
        };
        let module = name.trim_start_matches('.');
        if !self.full() {
            self.file.imports.push(Import {
                module: module.to_owned(),
                level: u32::try_from(name.len() - module.len()).unwrap_or(u32::MAX),
                named: Named::Module,
                line: line_of(node),
            });
        }
    }

    /// The static folder of `Flask(…)` and of `Blueprint(…)`: a path from
    /// the folder of the file (32b, D617).
    fn of_app(&mut self, node: Node<'_>, made: Made) {
        if !matches!(made, Made::Flask | Made::Blueprint) {
            return;
        }
        let given = arguments(node, self.source);
        let fixed = |name: &str| {
            given
                .of(&[name])
                .and_then(|node| fixed_text(node, self.source))
        };
        let folder = given
            .of(&["static_folder"])
            .and_then(|node| path(node, self.source, &self.names, &self.paths));
        let folder = match folder {
            Some(path) => path.path,
            None if made == Made::Flask && given.of(&["static_folder"]).is_none() => {
                "static".to_owned()
            }
            None => return,
        };
        let name = folder.rsplit('/').next().unwrap_or("static").to_owned();
        let at = fixed("static_url_path").unwrap_or_else(|| format!("/{name}"));
        let prefix = fixed("url_prefix").filter(|_| made == Made::Blueprint);
        self.file.served.push(Served {
            path: FilePath {
                from_file: true,
                path: folder,
            },
            at: format!("{}{at}", prefix.unwrap_or_default().trim_end_matches('/')),
        });
    }

    /// `app.mount("/static", StaticFiles(directory="static"))`.
    fn mount(&mut self, node: Node<'_>) {
        let given = arguments(node, self.source);
        let Some(files) = given.at(1, &["app"]).map(bare) else {
            return;
        };
        let is_static = files.kind() == "call"
            && files
                .child_by_field_name("function")
                .and_then(|function| self.names.full(function, self.source))
                .is_some_and(|full| full.ends_with("StaticFiles"));
        if !is_static {
            return;
        }
        let folder = arguments(files, self.source)
            .at(0, &["directory"])
            .and_then(|node| path(node, self.source, &self.names, &self.paths));
        let at = given
            .at(0, &["path"])
            .and_then(|node| fixed_text(node, self.source));
        if let (Some(path), Some(at)) = (folder, at) {
            self.file.served.push(Served {
                path,
                at: if at.is_empty() { "/".to_owned() } else { at },
            });
        }
    }
}
