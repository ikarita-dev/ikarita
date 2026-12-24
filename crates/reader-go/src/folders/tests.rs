use ikarita_model::{
    FOLDER_NOT_FIXED, Folder, PartFact, Place, SERVED_NOT_FIXED, SERVED_NOT_HERE, StableName,
    TWO_FOLDERS,
};

use super::folder_calls;
use crate::modules::Module;
use crate::package::ReadPackage;
use crate::parse::GoParser;
use crate::paths::folder_of;

/// The facts of a module in the root folder: its Go files with their text,
/// and the other files of the tree.
struct Facts {
    reads: Vec<(String, bool)>,
    served: Vec<(String, Option<String>)>,
    entries: Vec<(String, String)>,
}

fn facts(sources: &[(&str, &str)], others: &[&str]) -> Facts {
    let mut files: Vec<String> = sources.iter().map(|(path, _)| (*path).to_owned()).collect();
    files.extend(others.iter().map(|path| (*path).to_owned()));
    files.sort();
    let mut packages: Vec<ReadPackage> = Vec::new();
    for (path, source) in sources {
        let file = GoParser::new().unwrap().parse(source.as_bytes());
        // The parse child gives the facts as JSON.
        let text = serde_json::to_string(&file.expect("the file parses")).unwrap();
        let content = ((*path).to_owned(), serde_json::from_str(&text).unwrap());
        let folder = Folder::new(folder_of(path)).unwrap();
        let import_path = match folder.as_str() {
            "." => "a.dev/shop".to_owned(),
            folder => format!("a.dev/shop/{folder}"),
        };
        if let Some(same) = packages.iter_mut().find(|p| p.import_path == import_path) {
            same.content.push(content);
            continue;
        }
        let mut part = PartFact::new(
            StableName::of_go_package(&folder),
            &crate::kinds::GO_PACKAGE,
            ".",
            Place::file(path),
        );
        part.folder = Some(folder);
        packages.push(ReadPackage {
            part,
            import_path,
            content: vec![content],
            broken: Vec::new(),
            refused: Vec::new(),
            second: Vec::new(),
            pattern_entries: Vec::new(),
        });
    }
    let modules = [Module {
        go_mod: "go.mod".to_owned(),
        folder: Folder::new(".").unwrap(),
        name: StableName::from_text("go-module:."),
        path: "a.dev/shop".to_owned(),
        packages: Vec::new(),
    }];
    let owners = vec![0; packages.len()];
    let found = folder_calls(&files, &packages, &owners, &modules);
    let entries = found.entries.into_iter().map(|entry| {
        let place = entry.place.unwrap();
        (
            entry.text,
            format!("{}:{}", place.path, place.line.unwrap()),
        )
    });
    Facts {
        reads: found.reads.into_iter().map(|r| (r.path, r.open)).collect(),
        served: found
            .served
            .into_iter()
            .map(|s| (s.to_path, s.served_at))
            .collect(),
        entries: entries.collect(),
    }
}

/// The facts of one file `main.go` with these imports and this body of a
/// function, for a tree with a content and a static folder.
fn body(imports: &[&str], body: &str) -> Facts {
    let imports: String = imports
        .iter()
        .map(|path| format!("import \"{path}\"\n"))
        .collect();
    let source = format!("package main\n{imports}func main() {{\n{body}\n}}\n");
    facts(
        &[("main.go", &source)],
        &[
            "content/post/one.md",
            "content/two.md",
            "static/css/app.css",
            "static/index.html",
        ],
    )
}

fn read(path: &str, open: bool) -> Vec<(String, bool)> {
    vec![(path.to_owned(), open)]
}

fn serve(path: &str, at: Option<&str>) -> Vec<(String, Option<String>)> {
    vec![(path.to_owned(), at.map(str::to_owned))]
}

#[test]
fn each_call_that_reads_gives_its_path() {
    let imports = ["os", "io/ioutil", "path/filepath", "path", "fmt"];
    for (call, path, open) in [
        ("os.ReadFile(\"content/two.md\")", "content/two.md", false),
        ("os.Open(\"./content/two.md\")", "content/two.md", false),
        ("os.ReadDir(\"content\")", "content", false),
        ("ioutil.ReadFile(`content/two.md`)", "content/two.md", false),
        ("ioutil.ReadDir(\"content/\")", "content", false),
        ("filepath.Glob(\"content/*/*.md\")", "content", false),
        ("filepath.Walk(\"content/post\", f)", "content/post", false),
        (
            "filepath.WalkDir(\"content/post\", f)",
            "content/post",
            false,
        ),
        ("os.DirFS(\"content\")", "content", false),
        (
            "os.ReadFile(\"content/\" + slug + \".md\")",
            "content",
            true,
        ),
        (
            "os.ReadFile(\"content/post/p-\" + slug)",
            "content/post",
            true,
        ),
        (
            "os.ReadFile(filepath.Join(\"content\", \"two.md\"))",
            "content/two.md",
            false,
        ),
        ("os.ReadFile(path.Join(\"content\", slug))", "content", true),
        (
            "os.ReadFile(fmt.Sprintf(\"content/%s.md\", slug))",
            "content",
            true,
        ),
        (
            "folder := \"content\"; os.ReadFile(folder + \"/\" + slug)",
            "content",
            true,
        ),
    ] {
        let found = body(&imports, call);
        assert_eq!(found.reads, read(path, open), "{call}");
        assert_eq!(found.entries, [], "{call}");
    }
}

#[test]
fn a_path_that_is_not_fixed_gives_an_entry_at_its_first_line() {
    let found = body(&["os"], "os.ReadFile(name)\nos.ReadFile(name + \"/x\")");
    assert_eq!(found.reads, []);
    let entry = (FOLDER_NOT_FIXED.to_owned(), "main.go:4".to_owned());
    assert_eq!(found.entries, [entry]);
    let found = body(&["net/http"], "http.Dir(config.Files)");
    let entry = (SERVED_NOT_FIXED.to_owned(), "main.go:4".to_owned());
    assert_eq!(found.entries, [entry]);
}

#[test]
fn a_method_and_a_variable_with_the_name_of_an_import_are_no_call_of_the_library() {
    let found = body(&["net/http"], "store.ReadFile(\"content/two.md\")");
    assert_eq!(found.reads, []);
    let found = body(&["os"], "os := fake(); os.ReadFile(\"content/two.md\")");
    assert_eq!(found.reads, []);
}

#[test]
fn a_path_starts_at_the_module_the_package_or_the_root() {
    let source = "package main\nimport \"os\"\nfunc main() { os.ReadFile(\"data/a.md\") }\n";
    let found = facts(&[("cmd/web/main.go", source)], &["data/a.md"]);
    assert_eq!(found.reads, read("data/a.md", false));
    let found = facts(&[("cmd/web/main.go", source)], &["cmd/web/data/a.md"]);
    assert_eq!(found.reads, read("cmd/web/data/a.md", false));
    // Two places fit: no box, and the entry says it.
    let both = ["cmd/web/data/a.md", "data/a.md"];
    let found = facts(&[("cmd/web/main.go", source)], &both);
    assert_eq!(found.reads, []);
    let entry = (TWO_FOLDERS.to_owned(), "cmd/web/main.go:3".to_owned());
    assert_eq!(found.entries, [entry]);
}

#[test]
fn each_file_server_gives_its_folder_and_its_path() {
    let http = ["net/http"].as_slice();
    let gin = ["github.com/gin-gonic/gin", "net/http"].as_slice();
    let echo = [
        "github.com/labstack/echo/v4",
        "github.com/labstack/echo/v4/middleware",
    ];
    let fiber = [
        "github.com/gofiber/fiber/v3",
        "github.com/gofiber/fiber/v3/middleware/static",
    ];
    for (imports, call, at) in [
        (
            http,
            "http.Handle(\"/\", http.FileServer(http.Dir(\"static\")))",
            Some("/"),
        ),
        (
            http,
            "http.Handle(\"GET /s/\", http.StripPrefix(\"/s/\", http.FileServer(http.Dir(\"static\"))))",
            Some("/s"),
        ),
        (
            http,
            "files := http.FileServer(http.Dir(\"static\")); r.Handle(\"/s/*\", http.StripPrefix(\"/s\", files))",
            Some("/s"),
        ),
        (
            http,
            "r.PathPrefix(\"/\").Handler(http.FileServer(http.Dir(\"static\")))",
            Some("/"),
        ),
        (
            http,
            "files := http.FileServer(http.Dir(\"static\")); use(files)",
            None,
        ),
        (
            http,
            "http.StripPrefix(base, http.FileServer(http.Dir(\"static\")))",
            None,
        ),
        (http, "http.ServeFile(w, r, \"static/index.html\")", None),
        (gin, "r.Static(\"/assets\", \"./static\")", Some("/assets")),
        (
            gin,
            "r.StaticFS(\"/assets\", http.Dir(\"static\"))",
            Some("/assets"),
        ),
        (gin, "r.StaticFile(\"/\", \"static/index.html\")", None),
        (
            gin,
            "g := r.Group(\"/v1\"); g.Static(\"/assets\", \"static\")",
            None,
        ),
        (echo.as_slice(), "e.Static(\"/\", \"static\")", Some("/")),
        (
            echo.as_slice(),
            "e.File(\"/\", \"static/index.html\")",
            None,
        ),
        (
            echo.as_slice(),
            "e.Use(middleware.Static(\"static\"))",
            None,
        ),
        (
            fiber.as_slice(),
            "app.Static(\"/a\", \"./static\")",
            Some("/a"),
        ),
        (
            fiber.as_slice(),
            "app.Use(\"/a\", static.New(\"./static\"))",
            Some("/a"),
        ),
        (
            ["github.com/gin-contrib/static"].as_slice(),
            "r.Use(static.Serve(\"/\", static.LocalFile(\"./static\", false)))",
            Some("/"),
        ),
    ] {
        let found = body(imports, call);
        assert_eq!(found.served, serve("static", at), "{call}");
        assert_eq!(found.reads, [], "{call}");
    }
}

/// A file of the package `web` with one variable of `//go:embed`.
fn embedded(pattern: &str, rest: &str) -> String {
    format!(
        "package web\nimport (\n\"embed\"\n\"html/template\"\n\"io/fs\"\n\"net/http\"\n)\n//go:embed {pattern}\nvar files embed.FS\n{rest}\n"
    )
}

#[test]
fn an_embedded_folder_is_what_the_code_does_with_it() {
    let tree = ["web/dist/app.js", "web/pages/a.html", "web/posts/a.md"];
    let one = |pattern: &str, rest: &str| facts(&[("web/web.go", &embedded(pattern, rest))], &tree);
    // The program serves it, also below a folder of the variable.
    let found = one(
        "all:dist/*",
        "func f() { sub, _ := fs.Sub(files, \"dist\"); http.Handle(\"/\", http.FileServer(http.FS(sub))) }",
    );
    assert_eq!(found.served, serve("web/dist", Some("/")));
    let found = one(
        "dist",
        "func f() { http.Handle(\"/\", http.FileServerFS(files)) }",
    );
    assert_eq!(found.served, serve("web/dist", Some("/dist")));
    // A template engine reads it.
    let found = one(
        "pages/*.html",
        "var t = template.Must(template.ParseFS(files, \"pages/*\"))",
    );
    assert_eq!((found.served, found.reads), (vec![], vec![]));
    // The code does not say it: the files of the folder do.
    let found = one("posts", "");
    assert_eq!(found.reads, read("web/posts", false));
    let found = one("dist", "");
    assert_eq!(found.served, serve("web/dist", None));
}

#[test]
fn an_embedded_folder_goes_through_the_names_of_the_packages() {
    let web = embedded(
        "dist",
        "func Assets() fs.FS { sub, err := fs.Sub(files, \"dist\"); if err != nil { panic(err) }; return sub }",
    );
    let main = "package main\nimport (\n\"net/http\"\n\"a.dev/shop/web\"\n)\nvar server = http.FileServer(http.FS(web.Assets()))\nfunc main() { http.Handle(\"/app/\", http.StripPrefix(\"/app\", server)) }\n";
    let found = facts(
        &[("main.go", main), ("web/web.go", &web)],
        &["web/dist/app.js"],
    );
    assert_eq!(found.served, serve("web/dist", Some("/app")));
}

#[test]
fn a_pattern_below_another_pattern_gives_no_second_line() {
    let source = embedded("dist dist/js", "");
    let found = facts(&[("web/web.go", &source)], &["web/dist/js/app.js"]);
    assert_eq!(found.served, serve("web/dist", None));
}

#[test]
fn what_is_no_content_gives_no_read() {
    let imports = "package web\nimport \"embed\"\n";
    for (pattern, tree) in [
        ("migrations", "web/migrations/1.md"),
        ("sql/*.sql", "web/sql/a.sql"),
        ("queries.sql", "web/queries.sql"),
        ("templates", "web/templates/a.txt"),
        ("mail/*.tmpl", "web/mail/a.tmpl"),
        ("testdata", "web/testdata/a.md"),
        ("version.txt", "web/other/a.md"),
    ] {
        let source = format!("{imports}//go:embed {pattern}\nvar files embed.FS\n");
        let found = facts(&[("web/web.go", &source)], &[tree]);
        assert_eq!((found.reads, found.served), (vec![], vec![]), "{pattern}");
        assert_eq!(found.entries, [], "{pattern}");
    }
}

#[test]
fn a_served_folder_outside_the_repository_gives_an_entry_or_the_place_of_the_build() {
    let found = body(&["net/http"], "http.FileServer(http.Dir(\"/var/www\"))");
    let entry = (SERVED_NOT_HERE.to_owned(), "main.go:4".to_owned());
    assert_eq!((found.served, found.entries), (vec![], vec![entry]));
    // The core gives it to the website that builds it.
    let found = body(&["net/http"], "http.FileServer(http.Dir(\"static/dist\"))");
    assert_eq!(found.served, serve("static/dist", None));
}
