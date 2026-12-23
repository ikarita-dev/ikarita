//! Each call and each form of a path of 28a, "How a reader finds a content folder", for JavaScript.

use super::Start;
use crate::parse::{JsFile, JsParser};

fn read(source: &str) -> JsFile {
    JsParser::new().expect("grammars").read("lib/a.ts", source)
}

/// The start, the path and `…` for an open path.
fn paths(file: &JsFile) -> Vec<String> {
    file.reads
        .iter()
        .map(|read| {
            let start = match read.start {
                Start::App => "app:",
                Start::File => "file:",
            };
            let end = if read.open { "…" } else { "" };
            format!("{start}{}{end}", read.path)
        })
        .collect()
}

/// The one path of an expression in a call of `fs`.
fn path_of(expression: &str) -> Option<String> {
    let file = read(&format!(
        "import fs from \"node:fs\";\nimport path from \"node:path\";\nconst DIR = path.join(process.cwd(), \"content\");\nfs.readFileSync({expression});\n"
    ));
    assert!(!file.partial, "{expression}");
    assert_eq!(file.read_dynamic.is_some(), file.reads.is_empty());
    paths(&file).pop()
}

#[test]
fn each_call_of_fs_counts() {
    for name in super::READS {
        let file = read(&format!(
            "import {{ {name} }} from \"fs\";\n\n{name}(\"content/a.md\");\n"
        ));
        assert_eq!(paths(&file), ["app:content/a.md"], "{name}");
        assert_eq!(file.reads[0].line, 3);
    }
    let file = read("import fs from \"fs\";\nfs.writeFileSync(\"content/a.md\", x);\n");
    assert_eq!((paths(&file).len(), file.read_dynamic), (0, None));
}

#[test]
fn each_way_to_name_the_module() {
    for source in [
        "import fs from 'fs'; fs.readFileSync('c')",
        "import * as fs from 'node:fs'; fs.readdirSync('c')",
        "import fs from 'fs/promises'; await fs.readFile('c')",
        "import { readdir as list } from 'node:fs/promises'; await list('c')",
        "import { promises as fs } from 'fs'; await fs.readFile('c')",
        "import fs from 'fs'; await fs.promises.readFile('c')",
        "const fs = require('fs'); fs.readFileSync('c')",
        "const fs = require('fs').promises; fs.readFile('c')",
        "const { readFile, stat: info } = require('fs/promises'); info('c')",
        "const fs = await import('node:fs'); fs.existsSync('c')",
    ] {
        assert_eq!(paths(&read(source)), ["app:c"], "{source}");
    }
    for source in [
        "readFileSync('c')",
        "import fs from './fs'; fs.readFileSync('c')",
        "import { readFile } from 'other'; readFile('c')",
        "import fs from 'fs'; zip.readFile('c')",
    ] {
        let file = read(source);
        assert_eq!(
            (paths(&file).len(), file.read_dynamic),
            (0, None),
            "{source}"
        );
    }
}

#[test]
fn each_start_and_each_form_of_a_path() {
    for (expression, path) in [
        ("\"content/a.md\"", "app:content/a.md"),
        ("path.join(process.cwd(), \"content\")", "app:/content"),
        ("path.resolve(process.cwd(), \"a\", 'b')", "app:/a/b"),
        ("path.join(__dirname, \"../data\")", "file:/../data"),
        ("path.join(import.meta.dirname, 'data')", "file:/data"),
        ("path.resolve(\"content\", \"a.md\")", "app:content/a.md"),
        ("DIR", "app:/content"),
        ("path.join(DIR, \"lessons\")", "app:/content/lessons"),
        ("path.join(DIR, slug)", "app:/content…"),
        ("path.join(DIR, slug + \".md\")", "app:/content…"),
        (
            "path.join(DIR, \"lessons\", slug, \"a\")",
            "app:/content/lessons…",
        ),
        ("path.join(DIR, `${slug}.mdx`)", "app:/content…"),
        ("`${DIR}/lessons/${slug}.mdx`", "app:/content/lessons…"),
        ("`${DIR}/les${slug}`", "app:/content…"),
        ("`content/a.md`", "app:content/a.md"),
        ("DIR + \"/a.md\"", "app:/content/a.md"),
        ("(DIR as string)", "app:/content"),
        ("process.env.DIR ?? DIR", "app:/content"),
        ("path.join(process.cwd(), dir)", "app:…"),
    ] {
        assert_eq!(path_of(expression).as_deref(), Some(path), "{expression}");
    }
    for expression in ["file", "`${dir}/a.md`", "path.join(dir, \"a\")", "f()"] {
        assert_eq!(path_of(expression), None, "{expression}");
    }
}

#[test]
fn an_absolute_path_and_a_name_that_names_itself_give_nothing() {
    let file = read("import fs from 'fs'; fs.readFileSync('/etc/hosts')");
    assert_eq!((paths(&file).len(), file.read_dynamic), (0, None));
    let file = read("import fs from 'fs'; const a = b; const b = a; fs.readFileSync(a)");
    assert_eq!((paths(&file).len(), file.read_dynamic), (0, Some(1)));
}

#[test]
fn a_glob_stops_at_its_first_sign() {
    for (glob, path) in [
        ("\"/src/notes/*.md\"", vec!["app:src/notes"]),
        ("\"./notes/**/*.md\"", vec!["file:./notes"]),
        ("['../a/{x,y}/b.md', '!../a/z.md']", vec!["file:../a"]),
        ("'@/notes/*.md'", vec![]),
    ] {
        let file = read(&format!("const all = import.meta.glob({glob});"));
        assert_eq!(paths(&file), path, "{glob}");
    }
}

#[test]
fn the_loader_of_astro_has_its_folder_in_base() {
    let source = |options: &str| {
        format!("import {{ glob }} from \"astro/loaders\";\nconst x = glob({options});\n")
    };
    for (options, path) in [
        (
            "{ pattern: '**/*.md', base: './src/data/blog' }",
            "app:./src/data/blog",
        ),
        ("{ 'base': 'src/data/*/x' }", "app:src/data"),
    ] {
        assert_eq!(paths(&read(&source(options))), [path], "{options}");
    }
    assert_eq!(paths(&read(&source("{ pattern: '*.md' }"))).len(), 0);
    assert_eq!(read(&source("{ base: dir }")).read_dynamic, Some(2));
}

#[test]
fn names_that_name_each_other_many_times_end_fast() {
    let many = |name: &str| vec![name; 400].join(", ");
    let source = format!(
        "import fs from 'fs'; import path from 'path';\nconst d = 'x';\nconst c = path.join({});\nconst b = path.join({});\nconst a = path.join({});\nfs.readFileSync(path.join({}));\n",
        many("d"),
        many("c"),
        many("b"),
        many("a"),
    );
    let start = std::time::Instant::now();
    read(&source);
    assert!(start.elapsed().as_secs() < 5);
}
