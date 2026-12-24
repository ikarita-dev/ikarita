use crate::harness::TestRepo;
use crate::{alone, map_in_time};

/// The path and the text of the file `n` of a Django project of about 5 KB:
/// it imports the class of the next file, and the class of a file 60 files
/// on through the `__init__.py` of its app.
fn python_file(n: usize) -> (String, String) {
    let place = |n: usize| {
        let folder = ["models", "services", "views"][n % 3];
        format!("area{}.{folder}.item{n}", n % 20)
    };
    let next = (n + 1) % 1_000;
    let near = (n + 60) % 1_000;
    let methods: String = (0..45)
        .map(|k| {
            format!(
                "    def step{k}(self, value: str) -> str:\n        # The step {k} of the item.\n        return value + \"a text {k}\"\n\n"
            )
        })
        .collect();
    let (base, import) = if n.is_multiple_of(3) {
        ("models.Model", "from django.db import models\n")
    } else {
        ("object", "")
    };
    let text = format!(
        "\"\"\"The item {n} of the area.\"\"\"\n\n{import}from {} import Item{next}\nfrom area{} import Item{near}\n\n\nclass Item{n}({base}):\n    def next(self, near: Item{near}) -> Item{next}:\n        return Item{next}(near)\n\n{methods}",
        place(next),
        near % 20
    );
    (format!("{}.py", place(n).replace('.', "/")), text)
}

#[test]
fn a_thousand_python_files_have_their_map_in_time() {
    let _alone = alone();
    let repo = TestRepo::new();
    repo.write(
        "manage.py",
        "import os\n\nos.environ.setdefault(\"DJANGO_SETTINGS_MODULE\", \"site.settings\")\n",
    );
    repo.write("requirements.txt", "django\n");
    let apps: String = (0..20).map(|area| format!("\"area{area}\", ")).collect();
    repo.write(
        "site/settings.py",
        &format!(
            "INSTALLED_APPS = [{apps}]\nDATABASES = {{\"default\": {{\"ENGINE\": \"django.db.backends.mysql\"}}}}\n"
        ),
    );
    for area in 0..20 {
        let names: String = (0..1_000)
            .filter(|n| n % 20 == area)
            .map(|n| {
                let folder = ["models", "services", "views"][n % 3];
                format!("from .{folder}.item{n} import Item{n}\n")
            })
            .collect();
        repo.write(&format!("area{area}/__init__.py"), &names);
    }
    for n in 0..1_000 {
        let (path, text) = python_file(n);
        repo.write(&path, &text);
    }
    repo.commit_all();
    let ran = map_in_time(&repo, "python");
    let count = |word: &str| ran.stdout.matches(word).count();
    assert_eq!(
        count("\"kind\": \"python-file\"") + count("\"kind\":\"python-file\""),
        1_001,
        "each Python file but a quiet `__init__.py` is a part"
    );
    // Each file imports the next one and one through its package.
    assert_eq!(count("\"import\""), 2_000);
    assert!(ran.stdout.contains("database:mysql"), "the models use it");
}
