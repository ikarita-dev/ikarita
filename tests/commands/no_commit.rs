//! No name of a file that is in no commit leaves the computer, except the
//! file that a part of code comes from (14a, "What a snapshot must never
//! hold", 7; D757, D780). The test puts files with a unique name into each
//! kind of folder and searches the complete bytes. It knows no field of
//! the snapshot, so a new field is in the test at once.

use std::fs;
use std::path::Path;

use serde_json::Value;

use super::harness::TestRepo;

/// In the name of each file that must not leave, with a capital first
/// letter too, for the forms that a framework gives a name.
const HIDDEN: &str = "secretzq";
/// In the name of the code that is a part: it stays (D757).
const PART: &str = "Visiblezq";

/// An example, its folders of files, and one new file of code.
pub struct App {
    example: &'static str,
    folders: &'static [(&'static str, &'static str)],
    code: &'static str,
    /// A committed file of code and a text of it; the new text shows or
    /// loads a hidden file.
    change: Option<(&'static str, &'static str, &'static str)>,
}

pub const APPS: [App; 6] = [
    App {
        example: "php-cakephp-library",
        folders: &[
            ("config", "php"),
            ("templates/Books", "php"),
            ("templates", "php"),
            ("webroot", "css"),
            ("webroot/css", "css"),
            ("plugins/Fines/templates/Fines", "php"),
        ],
        code: "src/Controller/VisiblezqController.php",
        change: Some((
            "src/Controller/BooksController.php",
            "class BooksController extends AppController\n{\n",
            "class BooksController extends AppController\n{\n    public function news()\n    {\n        return $this->render('aa_secretzq');\n    }\n\n",
        )),
    },
    // Its addresses have ways (35a).
    App {
        example: "php-cakephp-workshop",
        folders: &[
            ("config", "php"),
            ("templates/Repairs", "php"),
            ("webroot", "css"),
        ],
        code: "src/Controller/VisiblezqController.php",
        change: Some((
            "src/Controller/RepairsController.php",
            "$this->render('view');",
            "$this->render('aa_secretzq');",
        )),
    },
    App {
        example: "php-cakephp-colon-keys",
        folders: &[
            ("config", "php"),
            ("config/routes", "php"),
            ("webroot", "css"),
        ],
        code: "src/Controller/VisiblezqController.php",
        change: None,
    },
    App {
        example: "content-laravel",
        folders: &[
            ("config", "php"),
            ("content/recipes", "md"),
            ("content", "md"),
            ("resources/data", "json"),
            ("resources/views/recipes", "blade.php"),
            ("resources/views", "blade.php"),
            ("routes", "php"),
            ("public", "css"),
        ],
        code: "app/Http/Controllers/VisiblezqController.php",
        change: None,
    },
    App {
        example: "content-rails",
        folders: &[
            ("config", "yml"),
            ("content", "yml"),
            ("public", "html"),
            ("app/views/faqs", "html.erb"),
        ],
        code: "app/models/Visiblezq.rb",
        change: None,
    },
    App {
        example: "content-next",
        folders: &[
            ("content", "md"),
            ("content/lessons", "mdx"),
            ("public", "svg"),
            ("public/icons", "svg"),
        ],
        code: "lib/Visiblezq.ts",
        change: None,
    },
];

impl App {
    /// The app with a compared point, then with new files in no commit: in
    /// each folder the first and the last file by name, and a new folder;
    /// at the top a file, a folder and an ignored file.
    pub fn repo(&self) -> TestRepo {
        let repo = TestRepo::with_example(self.example);
        repo.write(".gitignore", "/private/\n");
        repo.commit_all();
        let text = |path: &str| match Path::new(path).extension().and_then(|end| end.to_str()) {
            Some("php") => "<?php\nreturn ['driver' => 'pgsql'];\n".to_owned(),
            Some("json") => "{}\n".to_owned(),
            _ => format!("{path}\n"),
        };
        for (folder, end) in self.folders {
            for name in ["aa_secretzq", "zz_secretzq", "secretzq_new/one"] {
                let path = format!("{folder}/{name}.{end}");
                repo.write(&path, &text(&path));
            }
        }
        for path in [
            "aa_secretzq.md",
            "secretzq_top/notes.txt",
            "private/secretzq.md",
        ] {
            repo.write(path, &text(path));
        }
        repo.write("secretzq_staged.md", "staged\n");
        repo.git(&["add", "secretzq_staged.md"]);
        let class = if self.code.ends_with(".php") {
            "<?php\nnamespace App\\Http\\Controllers;\nclass VisiblezqController {}\n"
        } else if self.code.ends_with(".rb") {
            "class Visiblezq\nend\n"
        } else {
            "export const visible = 1;\n"
        };
        repo.write(self.code, class);
        if let Some((path, old, new)) = self.change {
            let code = repo.read(path);
            assert!(code.contains(old), "{path}");
            repo.write(path, &code.replacen(old, new, 1));
        }
        repo
    }

    /// Checks the complete text that leaves the computer.
    pub fn check(&self, text: &str) {
        let lower = text.to_lowercase();
        let found: Vec<&str> = lower
            .match_indices(HIDDEN)
            .map(|(at, _)| {
                let start = (0..=at.saturating_sub(60))
                    .rev()
                    .find(|at| lower.is_char_boundary(*at));
                &lower[start.unwrap_or(0)..at + HIDDEN.len()]
            })
            .collect();
        assert!(found.is_empty(), "{}: {found:#?}", self.example);
        assert!(text.contains(PART), "{}: no {PART}", self.example);
    }
}

fn data(page: &str) -> Value {
    let (_, block) = page.split_once("id=\"ikarita-data\">").expect("the data");
    serde_json::from_str(block.split("</script>").next().expect("its end")).expect("JSON")
}

#[test]
fn a_page_in_a_file_names_no_file_that_is_in_no_commit() {
    for app in &APPS {
        let repo = app.repo();
        for since in ["HEAD", "HEAD~1"] {
            let ran = repo.run(&["open", "--out", "../tmp/map.html", "--since", since]);
            assert_eq!(ran.code, Some(0), "{}: {}", app.example, ran.stderr);
            let page = fs::read_to_string(repo.folder().join("tmp/map.html")).expect("the page");
            app.check(&page);
            // Each App is still there, with the parts inside it.
            assert!(data(&page)["now"]["parts"].as_array().expect("parts").len() > 3);
        }
    }
}

/// The parts of the folders with the same facts as at the commit: the new
/// files are not in a count, and a folder with only new files is no part.
#[test]
fn a_page_in_a_file_counts_only_the_files_in_a_commit() {
    let folders = |repo: &TestRepo| -> Vec<Value> {
        let ran = repo.run(&["open", "--out", "../tmp/map.html"]);
        assert_eq!(ran.code, Some(0), "{}", ran.stderr);
        let page = fs::read_to_string(repo.folder().join("tmp/map.html")).expect("the page");
        let mut parts = data(&page)["now"]["parts"]
            .as_array()
            .expect("parts")
            .clone();
        parts.retain(|part| {
            let name = part["name"].as_str().expect("a name");
            [
                "config-folder",
                "content-folder",
                "static-folder",
                "template-folder",
            ]
            .iter()
            .any(|kind| name.starts_with(kind))
        });
        parts
    };
    for app in APPS.iter().filter(|app| app.change.is_none()) {
        let clean = folders(&TestRepo::with_example(app.example));
        assert!(!clean.is_empty(), "{}", app.example);
        assert_eq!(folders(&app.repo()), clean, "{}", app.example);
    }
}

#[test]
fn a_repository_with_no_commit_keeps_its_app_and_its_code() {
    let repo = TestRepo::new();
    repo.copy(&super::harness::example("php-cakephp-library").join("repo"));
    let ran = repo.run(&["open", "--out", "../tmp/map.html"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let page = fs::read_to_string(repo.folder().join("tmp/map.html")).expect("the page");
    assert!(page.contains("php-file:src/Controller/BooksController.php"));
    assert!(!page.contains("main.css"));
}

/// The local page shows the new files to the person: only what leaves the
/// computer is without them.
#[test]
fn the_local_page_still_shows_the_new_files() {
    let repo = APPS[0].repo();
    let ci = std::ffi::OsString::from("true");
    let ran = repo.run_with(&["open", "--json"], &[("CI", &ci)]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let path = serde_json::from_str::<Value>(&ran.stdout).expect("JSON")["open"]["page"].clone();
    let page = fs::read_to_string(path.as_str().expect("the page")).expect("the page");
    assert!(page.contains("aa_secretzq.php"));
    let edits = &data(&page)["leaving"];
    assert!(!edits.as_array().expect("the edits").is_empty());
    assert!(!edits.to_string().contains(HIDDEN), "{edits}");
}
