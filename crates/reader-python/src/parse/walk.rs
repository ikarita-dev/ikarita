use std::collections::HashMap;

use tree_sitter::{Node, Tree};

use super::address::{addresses, is_client};
use super::collect::{Collector, is_alone};
use super::errors::errors;
use super::names::{Names, imports};
use super::path::{FilePath, Paths, path};
use super::reads::{has_read, reads};
use super::refs::of_type;
use super::setup::{Texts, texts};
use super::top::{Statements, top};
use super::{Made, PyFile, REFERENCES, bare, classes, databases, env, fixed_text, script, text};

pub(super) struct Walk<'s> {
    pub(super) source: &'s str,
    pub(super) file: PyFile,
    pub(super) names: Names,
    pub(super) paths: Paths,
    /// The lists of fixed texts of the names of the file.
    pub(super) lists: HashMap<String, Texts>,
    /// The classes of the file whose base is a web app.
    pub(super) subclasses: HashMap<String, Made>,
    /// True when the file imports a package of AWS.
    pub(super) aws: bool,
    pub(super) gradio: bool,
    pub(super) launch: bool,
    statements: Statements,
    /// The expressions that can still be read.
    pub(super) left: usize,
    /// The signs of an address in the comments and the docstrings.
    quoted: usize,
}

/// Visits each node of a tree with a cursor, not by recursion, and gives
/// the kinds of the nodes above it. It does not go into an error node below
/// the root, and not into a node that `visit` refuses.
fn each<'t>(
    tree: &'t Tree,
    limit: usize,
    mut visit: impl FnMut(Node<'t>, &[&'static str]) -> bool,
) {
    let mut cursor = tree.walk();
    let mut above: Vec<&'static str> = Vec::new();
    loop {
        let node = cursor.node();
        let descend = node.start_byte() < limit
            && (above.is_empty() || !node.is_error())
            && visit(node, &above);
        if descend && cursor.goto_first_child() {
            above.push(node.kind());
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return;
            }
            above.pop();
        }
    }
}

/// The number of signs of an address in a text.
fn signs(text: &str) -> usize {
    text.matches("://").count()
}

/// True for a name whose path another file can use: a path from the file, or
/// a text with a name such as `DATA_DIR`.
fn names_a_path((name, path): &(String, FilePath)) -> bool {
    path.from_file
        || ["DIR", "PATH", "FOLDER", "FILE", "ROOT"]
            .iter()
            .any(|word| name.contains(word))
}

/// The facts of a tree.
pub(super) fn facts_of(tree: &Tree, source: &str) -> PyFile {
    let (partial, limit) = errors(tree, source);
    let mut walk = Walk {
        source,
        file: PyFile {
            partial,
            ..PyFile::default()
        },
        names: Names::default(),
        paths: Paths::new(),
        lists: HashMap::new(),
        subclasses: HashMap::new(),
        aws: false,
        gradio: false,
        launch: false,
        statements: Statements::new(),
        left: super::web::EXPRESSIONS,
        quoted: 0,
    };
    // The imports first: a name means what an import of any place gives it.
    each(tree, limit, |node, _| walk.import(node));
    each(tree, limit, |node, above| walk.node(node, above));
    if walk.gradio && walk.launch {
        walk.file.made.insert(Made::Gradio);
    }
    walk.file.script = script::dependencies(source);
    // A file is walked again only when its code can hold an address: many
    // files have one only in the comment of their licence.
    let client = walk.file.imports.iter().any(|i| is_client(&i.module));
    let address = client || signs(source) > walk.quoted;
    let read = has_read(source);
    if address || read {
        let collector = Collector::new(tree, source, limit);
        if address {
            addresses(&collector, &walk.names, &mut walk.file);
        }
        if read {
            reads(&collector, &walk.names, &mut walk.file);
        }
    }
    let paths = std::mem::take(&mut walk.paths);
    walk.file.paths = paths.into_iter().filter(names_a_path).collect();
    let statements = std::mem::take(&mut walk.statements);
    let root = tree.root_node();
    top(
        root,
        source,
        &walk.names,
        &statements,
        limit,
        &mut walk.left,
        &mut walk.file,
    );
    walk.file.quiet &= !partial;
    walk.file
}

impl Walk<'_> {
    /// Takes the imports of one statement; false when it is one.
    fn import(&mut self, node: Node<'_>) -> bool {
        if !matches!(node.kind(), "import_statement" | "import_from_statement") {
            return node.kind() != "future_import_statement";
        }
        for (import, locals) in imports(node, self.source, &mut self.names) {
            if self.full() {
                break;
            }
            self.aws |= matches!(
                import.module.split('.').next(),
                Some("boto3" | "aioboto3" | "aiobotocore" | "botocore")
            );
            self.statements
                .entry(node.start_byte())
                .or_default()
                .push((self.file.imports.len(), locals));
            self.file.imports.push(import);
        }
        false
    }

    /// Takes the facts of one node; false when its children give no more.
    fn node(&mut self, node: Node<'_>, above: &[&'static str]) -> bool {
        if matches!(node.kind(), "call" | "subscript")
            && let Some(read) = env::read(node, self.source, &self.names)
            && !self.full()
        {
            self.file.env.push(read);
        }
        match node.kind() {
            "import_statement" | "import_from_statement" => return false,
            "comment" => {
                self.quoted += signs(text(node, self.source));
                return false;
            }
            "string" if is_alone(node) => {
                self.quoted += signs(text(node, self.source));
                return false;
            }
            "call" => self.call(node, above),
            "decorated_definition" => {
                self.decorated(node);
                self.timed(node);
            }
            "for_statement" => self.each_of(node),
            "if_statement" if above.is_empty() || above == ["module"] => {
                let test = node.child_by_field_name("condition");
                self.file.web.runs |=
                    test.is_some_and(|test| text(test, self.source).starts_with("__name__"));
            }
            "typed_parameter" => self.parameter(node),
            "class_definition" => {
                self.made_class(node);
                if classes::is_settings(node, self.source, &self.names) {
                    let reads = classes::settings(node, self.source);
                    self.file.env.extend(reads.env);
                    self.file.engines.extend(reads.engines);
                }
            }
            "assignment" | "augmented_assignment" => self.assignment(node, above),
            _ => {}
        }
        true
    }

    fn assignment(&mut self, node: Node<'_>, above: &[&'static str]) {
        let in_class = above.contains(&"class_definition");
        if in_class && let Some(kind) = node.child_by_field_name("type") {
            let written = text(kind, self.source);
            if (written.starts_with("Mapped") || written.contains(['"', '\''])) && !self.full() {
                self.file.refs.extend(of_type(kind, self.source));
            }
        }
        let (Some(left), Some(right)) = (
            node.child_by_field_name("left"),
            node.child_by_field_name("right"),
        ) else {
            return;
        };
        let choice = above.iter().any(|kind| {
            matches!(
                *kind,
                "if_statement" | "elif_clause" | "else_clause" | "try_statement"
            )
        });
        self.set(node, choice, above);
        self.beat(left, right);
        // `app.config["SQLALCHEMY_DATABASE_URI"]`, `DATABASES["default"]`
        let name = match left.kind() {
            "identifier" => text(left, self.source).to_owned(),
            "subscript" => left
                .child_by_field_name("subscript")
                .and_then(|key| fixed_text(key, self.source))
                .unwrap_or_default(),
            _ => return,
        };
        if let Some(word) = databases::of_value(&name, right, self.source, choice) {
            self.file.engines.push(word);
        }
        if left.kind() != "identifier" || above.contains(&"function_definition") {
            return;
        }
        if let Some(path) = path(right, self.source, &self.names, &self.paths) {
            self.paths.entry(name.clone()).or_insert(path);
        }
        let base = right
            .child_by_field_name("function")
            .is_some_and(|function| {
                let name = text(function, self.source);
                matches!(
                    name.rsplit('.').next(),
                    Some("declarative_base" | "automap_base")
                )
            });
        if base {
            self.file.table_base.push(name.clone());
        }
        let list = texts(right, self.source);
        if !list.is_empty() {
            self.lists.insert(name.clone(), list);
        }
        self.file.settings.extend(super::settings::setting(
            &name,
            bare(right),
            self.source,
            &self.names,
            &self.paths,
        ));
    }

    /// True when the file has its most references.
    pub(super) fn full(&mut self) -> bool {
        let full =
            self.file.imports.len() + self.file.refs.len() + self.file.env.len() >= REFERENCES;
        self.file.over |= full;
        full
    }
}
