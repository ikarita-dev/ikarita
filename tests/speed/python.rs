use crate::count;
use crate::harness::TestRepo;

/// The path and the text of the file `n` of a Django project of about 5 KB:
/// it imports the class of the next file, and the class of a file 60 files
/// on through the `__init__.py` of its app, and its method shows a template.
fn python_file(n: usize, all: usize) -> (String, String) {
    let place = |n: usize| {
        let folder = ["models", "services", "views"][n % 3];
        format!("area{}.{folder}.item{n}", n % 20)
    };
    let next = (n + 1) % all;
    let near = (n + 60) % all;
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
    let shown = format!(
        "    def show(self, request):\n        return render(request, \"item{n}.html\")\n\n"
    );
    // An address and a file that the code reads, in each tenth file.
    let shown = if n.is_multiple_of(10) {
        format!(
            "{shown}    def ask(self):\n        with open(\"data/item{n}.csv\") as file:\n            return get(\"https://api{n}.acme.dev/items\", file.read())\n\n"
        )
    } else {
        shown
    };
    let text = format!(
        "\"\"\"The item {n} of the area.\"\"\"\n\nfrom django.shortcuts import render\n{import}from {} import Item{next}\nfrom area{} import Item{near}\n\n\nclass Item{n}({base}):\n    def next(self, near: Item{near}) -> Item{next}:\n        return Item{next}(near)\n\n{shown}{methods}",
        place(next),
        near % 20
    );
    (format!("{}.py", place(n).replace('.', "/")), text)
}

/// A notebook with 20 cells and the outputs of a run.
fn notebook(n: usize) -> String {
    let output = "iVBORw0KGgo".repeat(2_000);
    let cells: Vec<String> = (0..20)
        .map(|cell| {
            format!(
                "  {{\n   \"cell_type\": \"code\",\n   \"outputs\": [{{\"data\": {{\"image/png\": \"{output}\"}}}}],\n   \"source\": [\n    \"import json\\n\",\n    \"x = {cell}\\n\"\n   ]\n  }}"
            )
        })
        .collect();
    format!(
        "{{\n \"cells\": [\n  {{\"cell_type\": \"markdown\", \"source\": [\"# Lesson {n}\"]}},\n{}\n ]\n}}\n",
        cells.join(",\n")
    )
}

/// The number of the files of routes, each with three or four routes.
fn lists(all: usize) -> usize {
    all * 3 / 10
}

/// The routes of the file `at`, each to a view of an item.
fn routes(at: usize, all: usize) -> String {
    let mine: Vec<usize> = (0..all).filter(|n| n % lists(all) == at).collect();
    let mut text = String::from("from django.urls import path\n\n");
    for n in &mine {
        let folder = ["models", "services", "views"][n % 3];
        text += &format!("from area{}.{folder}.item{n} import Item{n}\n", n % 20);
    }
    text += "\nurlpatterns = [\n";
    for n in &mine {
        text += &format!("    path(\"item{n}/<int:pk>/\", Item{n}),\n");
    }
    text + "]\n"
}

pub fn write(repo: &TestRepo, all: usize) {
    repo.write(
        "manage.py",
        "import os\n\nos.environ.setdefault(\"DJANGO_SETTINGS_MODULE\", \"site.settings\")\n",
    );
    repo.write("requirements.txt", "django\n");
    let apps: String = (0..20).map(|area| format!("\"area{area}\", ")).collect();
    repo.write(
        "site/settings.py",
        &format!(
            "ROOT_URLCONF = \"site.urls\"\nINSTALLED_APPS = [{apps}]\nTEMPLATES = [{{\"DIRS\": [\"pages\"]}}]\nDATABASES = {{\"default\": {{\"ENGINE\": \"django.db.backends.mysql\"}}}}\n"
        ),
    );
    for area in 0..20 {
        let names: String = (0..all)
            .filter(|n| n % 20 == area)
            .map(|n| {
                let folder = ["models", "services", "views"][n % 3];
                format!("from .{folder}.item{n} import Item{n}\n")
            })
            .collect();
        repo.write(&format!("area{area}/__init__.py"), &names);
    }
    for n in 0..all {
        let (path, text) = python_file(n, all);
        repo.write(&path, &text);
        repo.write(&format!("pages/item{n}.html"), "<p>An item.</p>\n");
    }
    let includes: String = (0..lists(all))
        .map(|at| format!("    path(\"list{at}/\", include(\"routes.list{at}\")),\n"))
        .collect();
    repo.write(
        "site/urls.py",
        &format!("from django.urls import include, path\n\nurlpatterns = [\n{includes}]\n"),
    );
    for n in 0..all / 10 {
        repo.write(&format!("lessons/lesson{n}.ipynb"), &notebook(n));
        repo.write(&format!("data/item{}.csv", n * 10), "a,b\n");
    }
    for at in 0..lists(all) {
        repo.write(&format!("routes/list{at}.py"), &routes(at, all));
    }
}

/// The map has each part and each fact.
pub fn check(map: &str, all: usize) {
    assert_eq!(
        count(map, "\"kind\":\"python-file\""),
        all + 2 + lists(all),
        "each Python file but a quiet `__init__.py` is a part"
    );
    // Each file imports the next one and one through its package, and a
    // route imports its view.
    assert_eq!(count(map, "\"import\""), all * 3);
    assert_eq!(count(map, "\"django-route\""), all);
    assert_eq!(count(map, "\"django-template\""), all);
    assert_eq!(count(map, "\"python-notebook\""), all / 10);
    assert_eq!(count(map, "\"reads-folder\""), all / 10);
    assert_eq!(count(map, "\"address\""), all / 10);
    assert!(map.contains("database:mysql"), "the models use it");
}
