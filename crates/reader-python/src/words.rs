use std::collections::BTreeSet;

use ikarita_model::Output;

use crate::apps::{PyFiles, Source};
use crate::manifest::normal;
use crate::parse::{Class, Made, PyFile};
use crate::paths::{file_name, folder_of, in_folder, is_notebook};
use crate::run::Run;

/// The packages whose name is a tag, with the name of their import (32a).
const TAGS: [(&str, &str); 25] = [
    ("django", "django"),
    ("djangorestframework", "rest_framework"),
    ("wagtail", "wagtail"),
    ("fastapi", "fastapi"),
    ("flask", "flask"),
    ("starlette", "starlette"),
    ("celery", "celery"),
    ("sqlalchemy", "sqlalchemy"),
    ("sqlmodel", "sqlmodel"),
    ("pydantic", "pydantic"),
    ("click", "click"),
    ("typer", "typer"),
    ("mcp", "mcp"),
    ("fastmcp", "fastmcp"),
    ("streamlit", "streamlit"),
    ("gradio", "gradio"),
    ("langchain", "langchain"),
    ("langgraph", "langgraph"),
    ("litellm", "litellm"),
    ("transformers", "transformers"),
    ("torch", "torch"),
    ("tensorflow", "tensorflow"),
    ("scikit-learn", "sklearn"),
    ("pandas", "pandas"),
    ("apache-airflow", "airflow"),
];

/// The word, the outputs and the tags of an App (32a; D32, D204, D614).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Words {
    pub word: &'static str,
    pub outputs: Vec<Output>,
    pub tags: Vec<String>,
}

pub(crate) fn words(run: &Run, at: usize, kept: &[&str], files: &PyFiles) -> Words {
    let app = &run.apps.list[at];
    let manifest = run.apps.manifest(at);
    let package = manifest.is_some_and(|manifest| manifest.package);
    let scripts = manifest.is_some_and(|manifest| !manifest.scripts.is_empty());
    let mut made: BTreeSet<Made> = BTreeSet::new();
    let mut imports: BTreeSet<&str> = BTreeSet::new();
    for file in kept.iter().filter_map(|path| files.code(path)) {
        made.extend(&file.made);
        for import in file.imports.iter().filter(|import| import.level == 0) {
            imports.insert(import.module.split('.').next().unwrap_or_default());
        }
    }
    let notebooks = kept.iter().filter(|path| is_notebook(path)).count();
    let makes = |one: Made| made.contains(&one);
    // The code of a framework makes its own app in a helper; the package
    // with that name is no app.
    let is = |name: &str| {
        manifest
            .and_then(|m| m.name.as_deref())
            .is_some_and(|own| normal(own) == name)
    };
    let (word, output) = if !app.manage.is_empty() {
        ("Django project", Output::Website)
    } else if makes(Made::FastApi) && !is("fastapi") {
        ("FastAPI app", Output::Website)
    } else if makes(Made::Flask) && !is("flask") {
        ("Flask app", Output::Website)
    } else if makes(Made::McpServer) && !is("mcp") && !is("fastmcp") {
        ("MCP server", Output::Binary)
    } else if imports.contains("streamlit") && !package {
        ("Streamlit app", Output::Website)
    } else if makes(Made::Gradio) && !package {
        ("Gradio app", Output::Website)
    } else if makes(Made::Airflow) {
        ("Airflow project", Output::Binary)
    } else if package && scripts {
        ("command-line program", Output::Binary)
    } else if package {
        ("Python package", Output::Library)
    } else if notebooks > kept.len() - notebooks {
        ("Python notebooks", Output::Binary)
    } else if app.source == Source::Scripts {
        ("Python scripts", Output::Binary)
    } else {
        ("Python program", Output::Binary)
    };
    let mut outputs = vec![output];
    if output == Output::Website && scripts {
        outputs.push(Output::Binary);
    }
    let tags = TAGS
        .iter()
        .filter(|(name, import)| {
            !is(name) && (imports.contains(import) || manifest.is_some_and(|m| m.names(name)))
        })
        .map(|(name, _)| (*name).to_owned())
        .collect();
    Words {
        word,
        outputs,
        tags,
    }
}

/// The words of the files and folders of a Django app, by the name with no
/// `.py` (32b, D616).
const DJANGO: [(&str, &str); 11] = [
    ("models", "Django models"),
    ("views", "Django views"),
    ("urls", "Django URLs"),
    ("admin", "Django admin"),
    ("settings", "Django settings"),
    ("middleware", "Django middleware"),
    ("forms", "Django forms"),
    ("signals", "Django signals"),
    ("templatetags", "template tags"),
    ("serializers", "API serializers"),
    ("tasks", "Celery tasks"),
];

/// The folders of a Django project that hold its apps and its settings.
#[derive(Default)]
pub(crate) struct DjangoFolders {
    pub apps: BTreeSet<String>,
    settings: BTreeSet<String>,
    rest: bool,
    celery: bool,
}

impl DjangoFolders {
    pub(crate) fn new(run: &Run, at: usize, kept: &[&str], files: &PyFiles) -> Self {
        let app = &run.apps.list[at];
        if app.manage.is_empty() {
            return DjangoFolders::default();
        }
        let mut found = DjangoFolders::default();
        for path in kept {
            let folder = folder_of(path);
            let sign = matches!(file_name(path), "apps.py" | "models.py");
            if sign && folder != app.folder {
                found.apps.insert(folder.to_owned());
            }
            if file_name(folder) == "models" && folder_of(folder) != app.folder {
                found.apps.insert(folder_of(folder).to_owned());
            }
            if let Some(file) = files.code(path) {
                let imports = |name: &str| {
                    file.imports.iter().any(|import| {
                        import.level == 0 && import.module.split('.').next() == Some(name)
                    })
                };
                found.rest |= imports("rest_framework");
                found.celery |= imports("celery");
            }
            if let Some(settings) = path
                .strip_suffix("/settings.py")
                .or_else(|| path.split_once("/settings/").map(|(above, _)| above))
            {
                found.settings.insert(settings.to_owned());
            }
        }
        let own = |folder: &&String| run.apps.owner(&in_folder(folder, "x")) == Some(at);
        found.apps.extend(run.installed.iter().filter(own).cloned());
        found
    }

    /// The word of a file or a folder of the project.
    fn word(&self, path: &str) -> Option<&'static str> {
        let above = folder_of(path);
        if !path.ends_with(".py") && self.apps.contains(path) {
            return Some("Django app");
        }
        if file_name(path) == "commands" && file_name(above) == "management" {
            return Some("Django commands");
        }
        if !self.apps.contains(above) && !self.settings.contains(above) {
            return None;
        }
        let name = file_name(path);
        let stem = name.strip_suffix(".py").unwrap_or(name);
        let (_, word) = DJANGO.iter().find(|(known, _)| *known == stem)?;
        match stem {
            "serializers" if !self.rest => None,
            "tasks" if !self.celery => None,
            _ => Some(word),
        }
    }
}

/// True for a class that is a table of a database of SQLAlchemy, with the
/// bases that the files of the App declare.
fn is_table(class: &Class, bases: &BTreeSet<String>) -> bool {
    class.table
        || class.bases.iter().any(|base| {
            base.ends_with("db.Model") || bases.contains(base.rsplit('.').next().unwrap_or(base))
        })
}

/// The names of the base classes of the tables: `Base` of
/// `declarative_base()` and each class with the base `DeclarativeBase`.
pub(crate) fn table_bases<'f>(files: impl Iterator<Item = &'f PyFile>) -> BTreeSet<String> {
    let mut bases = BTreeSet::new();
    for file in files {
        for class in &file.classes {
            let declares = class.bases.iter().any(|base| {
                matches!(
                    base.rsplit('.').next(),
                    Some("DeclarativeBase" | "DeclarativeBaseNoMeta" | "AsyncAttrs")
                )
            });
            if declares {
                bases.insert(class.name.clone());
            }
        }
        bases.extend(file.table_base.iter().cloned());
    }
    bases
}

/// True for a file with the tables of a database.
pub(crate) fn has_tables(file: &PyFile, bases: &BTreeSet<String>) -> bool {
    file.classes.iter().any(|class| is_table(class, bases))
}

/// The word of a code file or a folder: of Django, else of what the code
/// makes.
pub(crate) fn word_of(
    path: &str,
    django: &DjangoFolders,
    file: Option<&PyFile>,
    bases: &BTreeSet<String>,
) -> Option<&'static str> {
    if let Some(word) = django.word(path) {
        return Some(word);
    }
    let file = file?;
    let web = file.made.contains(&Made::FastApi) || file.made.contains(&Made::Flask);
    if file.made.contains(&Made::Router) && !web {
        Some("FastAPI router")
    } else if file.made.contains(&Made::Blueprint) && !web {
        Some("Flask blueprint")
    } else if has_tables(file, bases) {
        Some("database models")
    } else {
        None
    }
}
