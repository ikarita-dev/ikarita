use super::{Import, JsFile, JsParser};

fn read(path: &str, source: &str) -> JsFile {
    JsParser::new().expect("grammars").read(path, source)
}

fn names(file: &JsFile) -> Vec<(&str, u32)> {
    file.imports
        .iter()
        .map(|Import { name, line }| (name.as_str(), *line))
        .collect()
}

#[test]
fn the_imports_of_the_example_js_imports() {
    let source = r#"import { b } from "./b.js";
import "./c";
export * from "./d";
import type { E } from "./e";
const f = require("./f.cjs");
const g = () => import("./g");
import "./b";
import "./style.css"; import data from "./data.json";
import React from "react"; import fs from "node:fs"; import path from "path";
import "./gone";
import x from "host-kit"; import y from "host-kit/y";
import "../../../outside";
import(name); import("./" + name); import(x13);
const text = 'import "./no"'; // import "./no"
import "./types";
"#;
    let file = read("src/a.ts", source);
    assert!(!file.partial);
    assert_eq!(
        names(&file),
        [
            ("./b.js", 1),
            ("./c", 2),
            ("./d", 3),
            ("./e", 4),
            ("./f.cjs", 5),
            ("./g", 6),
            ("./b", 7),
            ("./style.css", 8),
            ("./data.json", 8),
            ("react", 9),
            ("node:fs", 9),
            ("path", 9),
            ("./gone", 10),
            ("host-kit", 11),
            ("host-kit/y", 11),
            ("../../../outside", 12),
            ("./types", 15),
        ]
    );
    assert_eq!(file.dynamic, Some(13));
    assert_eq!(file.loads, None);
}

#[test]
fn require_with_equals_templates_types_and_loads() {
    let source = "import a = require(\"./a\");\nconst t = require(`./t`);\nconst u = require(`./${x}`);\ntype T = import(\"./type\").A;\nlet v: typeof import(\"./v\");\nnew URL(\"./x\", import.meta.url);\nimport.meta.glob(\"./*.ts\");\nexport { q } from './q';\n";
    let file = read("src/a.ts", source);
    assert_eq!(names(&file), [("./a", 1), ("./t", 2), ("./q", 8)]);
    assert_eq!(file.dynamic, Some(3));
    assert_eq!(file.loads, Some(6));
}

#[test]
fn a_file_with_an_error_keeps_its_imports_at_the_top() {
    let file = read(
        "src/new.ts",
        "import \"./a\";\nexport type * from \"./b\";\nimport \"./c\";\n",
    );
    assert!(file.partial);
    assert_eq!(names(&file), [("./a", 1), ("./b", 2), ("./c", 3)]);
    let file = read(
        "src/half.ts",
        "import \"./a\";\nexport function f( { return g(b }\nconst c = require(\"./c\");\n",
    );
    assert!(file.partial);
    assert_eq!(names(&file), [("./a", 1)]);
}

#[test]
fn flow_is_read_with_tsx_and_jsx_with_an_ampersand_is_read_in_part() {
    let file = read(
        "src/flow.js",
        "// @flow\nimport type { A } from \"./a\";\nexport const f = (a: string): A => a;\n",
    );
    assert!(!file.partial);
    assert_eq!(names(&file), [("./a", 2)]);
    let file = read(
        "src/Cart.tsx",
        "// Shows the cart. It has no state.\n\nexport const Cart = () => <p>Don't import \"./no\" & stop</p>;\n",
    );
    assert!(file.partial);
    assert!(file.imports.is_empty());
    assert_eq!(
        file.doc.map(|doc| doc.text),
        Some("Shows the cart. It has no state.".to_owned())
    );
}

#[test]
fn the_descriptions_of_the_example_js_descriptions() {
    let cases = [
        (
            "a.ts",
            "// Reads the cart.\n// Then it stops.\nimport \"./b\";\n",
            Some("Reads the cart.\nThen it stops."),
        ),
        (
            "b.ts",
            "/** Adds two numbers. */\nexport const add = 1;\n",
            None,
        ),
        (
            "c.ts",
            "/** Adds two numbers. */\n\nexport const add = 1;\n",
            Some("Adds two numbers."),
        ),
        (
            "d.tsx",
            "\"use client\";\n\n// The form of an order.\n\nexport const d = 1;\n",
            Some("The form of an order."),
        ),
        (
            "e.js",
            "#!/usr/bin/env node\n/* eslint-disable */\n// SPDX-License-Identifier: MIT\n\n// Prints a list.\nimport \"./c\";\n",
            Some("Prints a list."),
        ),
        (
            "f.ts",
            "/**\n * @file Keeps the prices.\n * @author A person\n */\nexport const f = 1;\n",
            Some("Keeps the prices."),
        ),
        ("g.ts", "// Only a comment.\n", Some("Only a comment.")),
        ("h.ts", "export const h = 1;\n// late\n", None),
    ];
    for (path, source, expected) in cases {
        let file = read(path, source);
        assert_eq!(
            file.doc.as_ref().map(|doc| doc.text.as_str()),
            expected,
            "{path}"
        );
    }
    let file = read(
        "f.ts",
        "/**\n * @file Keeps the prices.\n */\nexport const f = 1;\n",
    );
    let doc = file.doc.expect("a description");
    assert_eq!((doc.first_line, doc.last_line), (2, 2));
}

#[test]
fn a_comment_right_after_the_last_import_is_the_file_comment() {
    // D356: the first comment right after the last import, with an empty
    // line after it, a tag of a file, or two lines of text.
    let cases = [
        (
            "a.ts",
            "import { a } from \"./a\";\nimport b from \"./b\";\n\n// Reads the cart.\n\nexport const x = 1;\n",
            Some("Reads the cart."),
        ),
        (
            "b.ts",
            "import a from \"./a\";\n// Reads the cart\n// for the shop.\nexport const x = 1;\n",
            Some("Reads the cart\nfor the shop."),
        ),
        (
            "c.ts",
            "import a from \"./a\";\n/** @file Keeps the prices. */\nexport const x = 1;\n",
            Some("Keeps the prices."),
        ),
        (
            "d.ts",
            "import a from \"./a\";\n// Adds one.\nexport const x = 1;\n",
            None,
        ),
        (
            "e.ts",
            "import a from \"./a\";\nconst y = 2;\n\n// Late.\n\nexport const x = 1;\n",
            None,
        ),
        (
            "f.ts",
            "import a from \"./a\";\n// eslint-disable-next-line\n\nexport const x = 1;\n",
            None,
        ),
        (
            "g.ts",
            "// The first.\n\nimport a from \"./a\";\n\n// The second.\n\nexport const x = 1;\n",
            Some("The first."),
        ),
    ];
    for (path, source, expected) in cases {
        let file = read(path, source);
        assert_eq!(
            file.doc.as_ref().map(|doc| doc.text.as_str()),
            expected,
            "{path}"
        );
    }
    let file = read("a.ts", cases[0].1);
    let doc = file.doc.expect("a description");
    assert_eq!((doc.first_line, doc.last_line), (4, 4));
}

#[test]
fn an_export_from_line_counts_as_an_import() {
    // D356: a barrel with a comment at its top gets that comment.
    let file = read(
        "index.ts",
        "// The tables of the database.\n// One file for each table.\nexport * from \"./users\";\nexport { a } from \"./a\";\n",
    );
    assert_eq!(
        file.doc.as_ref().map(|doc| doc.text.as_str()),
        Some("The tables of the database.\nOne file for each table.")
    );
    let file = read(
        "index.ts",
        "export * from \"./users\";\n\n// The tables.\n\nexport const x = 1;\n",
    );
    assert_eq!(
        file.doc.as_ref().map(|doc| doc.text.as_str()),
        Some("The tables.")
    );
    let file = read("x.ts", "// Adds one.\nexport const x = 1;\n");
    assert_eq!(file.doc, None);
}

#[test]
fn over_ten_thousand_imports_the_first_count() {
    let source: String = (0..10_001)
        .map(|n| format!("import \"./m{n}\";\n"))
        .collect();
    let file = read("a.ts", &source);
    assert_eq!(file.imports.len(), 10_000);
    assert!(file.over);
}
