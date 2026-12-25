//! The words of the reasons (12d, "The reasons"), and what a file is by
//! its name.

use ikarita_model::{LeftOutReason, product_name};

/// Code of a language that a reader reads, in no part.
pub(super) const CODE: &str = "code in no part";
/// A file that no rule knows.
pub(super) const UNKNOWN: &str = concat!("not read by ", product_name!());
/// A hidden file that no rule knows has no reason (D750).
pub(super) const HIDDEN: &str = "";
pub(super) const DOCUMENTS: &str = "documents";
/// The committed map.
pub(super) const MAP: &str = "the map";
pub(super) const MAP_FOLDER: &str = concat!("docs/", product_name!(), "/");
pub(super) const EMPTY: &str = "empty";
pub(super) const THIRD_PARTY: &str = "third-party code";
pub(super) const LINK: &str = "a link";
pub(super) const REPOSITORY: &str = "another repository";
const TRANSLATIONS: &str = "translations";
pub(super) const TEMPLATES: &str = "templates";
/// The templates that give HTML.
pub(super) const HTML: &str = "HTML of the app";
const MIGRATIONS: &str = "migrations";
const ROUTES: &str = "routes";
const EXAMPLES: &str = "examples";
const BENCHMARKS: &str = "benchmarks";
const SCRIPTS: &str = "scripts";
const STORIES: &str = "stories";
const TYPES: &str = "types";
const SETTINGS: &str = "settings";
const GIT: &str = "settings of git";

/// The extensions of each kind of file.
const KINDS: &[(&str, &[&str])] = &[
    (DOCUMENTS, &["md", "mdx", "rst", "adoc", "txt", "pdf"]),
    (
        "images",
        &[
            "png", "jpg", "jpeg", "gif", "svg", "webp", "avif", "ico", "bmp",
        ],
    ),
    ("fonts", &["woff", "woff2", "ttf", "otf", "eot"]),
    (
        "sound and video",
        &["mp3", "wav", "ogg", "mp4", "webm", "mov"],
    ),
    ("styles", &["css", "scss", "sass", "less", "styl"]),
    (TRANSLATIONS, &["po", "pot", "mo", "xlf", "xliff", "arb"]),
    (
        HTML,
        &[
            "erb", "haml", "slim", "ctp", "phtml", "ejs", "pug", "gohtml",
        ],
    ),
    (
        TEMPLATES,
        &[
            "twig", "tpl", "j2", "jinja", "jinja2", "hbs", "mustache", "liquid", "njk", "tmpl",
            "gotmpl",
        ],
    ),
    ("web pages", &["html", "htm"]),
    ("SQL", &["sql"]),
    (
        SETTINGS,
        &[
            "toml",
            "yml",
            "yaml",
            "ini",
            "conf",
            "cfg",
            "env",
            "lock",
            "neon",
            "jsonc",
            "mod",
            "sum",
            "work",
            "properties",
            "gemspec",
            "ru",
            "dist",
        ],
    ),
    (
        "data files",
        &[
            "json", "xml", "csv", "tsv", "jsonl", "ndjson", "geojson", "parquet", "db", "sqlite",
            "sqlite3", "xlsx",
        ],
    ),
    (
        CODE,
        &[
            "rs", "go", "js", "jsx", "mjs", "cjs", "ts", "tsx", "mts", "cts", "vue", "svelte",
            "astro", "rb", "rake", "php", "py", "pyi", "ipynb",
        ],
    ),
];

/// The names, in lowercase, of each kind of file whose extension says
/// nothing or another thing.
const NAMES: &[(&str, &[&str])] = &[
    (
        DOCUMENTS,
        &[
            "license",
            "licence",
            "unlicense",
            "copying",
            "notice",
            "authors",
            "readme",
            "changelog",
        ],
    ),
    (
        SETTINGS,
        &[
            "makefile",
            "gnumakefile",
            "justfile",
            "dockerfile",
            "containerfile",
            "procfile",
            "gemfile",
            "rakefile",
            "brewfile",
            "vagrantfile",
            "package.json",
            "composer.json",
            "package-lock.json",
            "tsconfig.json",
            "jsconfig.json",
            "deno.json",
            "vercel.json",
            "turbo.json",
            "nx.json",
            "lerna.json",
            "biome.json",
            "phpunit.xml",
            "phpcs.xml",
            ".htaccess",
            ".editorconfig",
            ".env",
            ".dockerignore",
        ],
    ),
    (
        GIT,
        &[
            ".gitignore",
            ".gitattributes",
            ".gitmodules",
            ".mailmap",
            ".git-blame-ignore-revs",
        ],
    ),
];

/// The folders of the texts in other languages.
const LANGUAGES: [&str; 5] = ["lang", "locale", "locales", "translations", "i18n"];
/// The folders of the page templates.
const TEMPLATE_FOLDERS: [&str; 4] = ["templates", "template", "views", "layouts"];

fn folders(path: &str) -> impl Iterator<Item = String> {
    let folders = path.rsplit_once('/').map_or("", |(folders, _)| folders);
    folders.split('/').map(str::to_ascii_lowercase)
}

/// `requirements-dev.txt`, `tsconfig.build.json`.
fn named_settings(name: &str) -> bool {
    (name.starts_with("requirements") && name.ends_with(".txt"))
        || (name.starts_with("tsconfig") && name.ends_with(".json"))
}

/// The files that a service for CI reads.
pub(super) const CI: &str = "CI";

/// What a file is by its name, or `None`.
pub(super) fn kind(path: &str) -> Option<&'static str> {
    if path.starts_with(".github/workflows/") || path == ".gitlab-ci.yml" {
        return Some(CI);
    }
    let name = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    let stem = name.split(['.', '-']).next().unwrap_or(&name);
    let named = NAMES.iter().find(|(_, names)| {
        names.contains(&name.as_str())
            || (name.starts_with(".env.") && names.contains(&".env"))
            || (!name.contains('.') && names.contains(&stem))
            || (named_settings(&name) && names.contains(&".env"))
    });
    if let Some((word, _)) = named {
        return Some(word);
    }
    let (_, extension) = name.rsplit_once('.').filter(|(stem, _)| !stem.is_empty())?;
    let (word, _) = KINDS.iter().find(|(_, all)| all.contains(&extension))?;
    let data = matches!(*word, "data files" | SETTINGS | CODE);
    if data && folders(path).any(|name| LANGUAGES.contains(&name.as_str())) {
        return Some(TRANSLATIONS);
    }
    let page = matches!(extension, "html" | "htm" | "php" | "txt");
    if page && folders(path).any(|name| TEMPLATE_FOLDERS.contains(&name.as_str())) {
        return Some(template(path));
    }
    // `index.html.erb` gives HTML, `mail.txt.erb` and `Dockerfile.erb` do not.
    let inner = name.trim_end_matches(extension).trim_end_matches('.');
    if [HTML, TEMPLATES].contains(word) && inner.rsplit_once('.').is_some() {
        return Some(template(inner));
    }
    if *word == HTML && extension == "erb" {
        return Some(TEMPLATES);
    }
    Some(word)
}

/// A template is HTML when its name says so.
fn template(path: &str) -> &'static str {
    let html = [".html", ".htm", ".php"];
    if html
        .iter()
        .any(|end| path.to_ascii_lowercase().ends_with(end))
    {
        HTML
    } else {
        TEMPLATES
    }
}

/// Other words for a reason that repeats the name of its row, with the same
/// meaning (D758). The other reasons then say nothing.
const OTHER_WORDS: &[(&str, &str)] = &[
    (MIGRATIONS, "changes of the database"),
    (ROUTES, "URLs of the app"),
    (TRANSLATIONS, "texts in each language"),
    (EXAMPLES, "not part of the app"),
    (BENCHMARKS, "speed tests"),
    (SCRIPTS, "helper programs"),
    (STORIES, "examples of components"),
    (TYPES, "type definitions"),
];

/// `Migrations`, `migration` and `__migrations__` are one name.
fn singular(name: &str) -> String {
    let name = name
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase();
    match name.strip_suffix("ies") {
        Some(stem) => format!("{stem}y"),
        None => name.strip_suffix('s').unwrap_or(&name).to_owned(),
    }
}

/// The reason of a row with these names: a chain of folders is one row. A
/// reason that repeats a name says nothing new (D758).
pub(super) fn new_word<'w>(word: &'w str, names: &[&str]) -> &'w str {
    let said = singular(word);
    if !names.iter().any(|name| singular(name) == said) {
        return word;
    }
    OTHER_WORDS
        .iter()
        .find(|(known, _)| *known == word)
        .map_or("", |(_, other)| *other)
}

/// The word of the reason of a reader for one path.
pub(super) fn left_word(reason: LeftOutReason, path: &str) -> &'static str {
    let within = |names: &[&str]| folders(path).any(|name| names.contains(&name.as_str()));
    match reason {
        LeftOutReason::Tests => "test code",
        LeftOutReason::Benchmarks => BENCHMARKS,
        LeftOutReason::Examples if within(&TEMPLATE_FOLDERS) && !within(&["examples"]) => {
            template(path)
        }
        LeftOutReason::Examples => EXAMPLES,
        LeftOutReason::Stories => STORIES,
        LeftOutReason::Scripts if within(&["migrations", "migrate"]) => MIGRATIONS,
        LeftOutReason::Scripts if within(&["bin"]) => "command line",
        LeftOutReason::Scripts => SCRIPTS,
        LeftOutReason::Helpers => "one-time helpers",
        LeftOutReason::Configuration if within(&LANGUAGES) => TRANSLATIONS,
        LeftOutReason::Configuration if within(&["routes"]) => ROUTES,
        LeftOutReason::Configuration => SETTINGS,
        LeftOutReason::Generated => "generated code",
        LeftOutReason::Built => "built files",
        LeftOutReason::Types => TYPES,
        LeftOutReason::Minified => "minified code",
        LeftOutReason::Packaging => "packaging",
        LeftOutReason::ThirdParty => THIRD_PARTY,
    }
}

/// True for a file that only keeps its folder in git.
pub(super) fn keeps_folder(path: &str) -> bool {
    matches!(
        path.rsplit('/').next(),
        Some(".gitkeep" | ".keep" | ".gitignore")
    )
}
