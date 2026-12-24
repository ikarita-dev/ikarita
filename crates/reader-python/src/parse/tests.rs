use super::*;

pub(crate) fn read(source: &str) -> PyFile {
    PyParser::new().expect("a parser").code(source)
}

fn modules(file: &PyFile) -> Vec<(u32, &str, &Named, u32)> {
    file.imports
        .iter()
        .map(|i| (i.level, i.module.as_str(), &i.named, i.line))
        .collect()
}

fn names(list: &[&str]) -> Named {
    Named::Names(list.iter().map(|name| (*name).to_owned()).collect())
}

#[test]
fn each_form_of_an_import_counts_at_any_place() {
    let file = read(
        "from __future__ import annotations\nimport a.b, c as d\nfrom a import b as c, e\nfrom . import f\nfrom ..g.h import (\n    i,\n)\nfrom j import *\nif TYPE_CHECKING:\n    from k import l\ndef m():\n    import n\ntry:\n    import o\nexcept ImportError:\n    pass\nimportlib.import_module('p.q')\nimportlib.import_module('.r', __package__)\nimportlib.import_module(name)\n",
    );
    assert_eq!(
        modules(&file),
        [
            (0, "a.b", &Named::Module, 2),
            (0, "c", &Named::Module, 2),
            (0, "a", &names(&["b", "e"]), 3),
            (1, "", &names(&["f"]), 4),
            (2, "g.h", &names(&["i"]), 5),
            (0, "j", &Named::Star, 8),
            (0, "k", &names(&["l"]), 10),
            (0, "n", &Named::Module, 12),
            (0, "o", &Named::Module, 14),
            (0, "p.q", &Named::Module, 17),
            (1, "r", &Named::Module, 18),
        ]
    );
    assert_eq!((file.dynamic, file.stars.as_slice()), (Some(19), &[5][..]));
}

#[test]
fn the_names_of_the_top_level() {
    let file = read(
        "from a import B, C as D\nimport e.f as g\ntry:\n    from h import I\nexcept ImportError:\n    I = None\nJ, (K, L) = 1, (2, 3)\nM: int = 1\n@x\ndef n(): pass\nclass O: pass\nwith p() as q:\n    R = 1\ndef s():\n    T = 1\n",
    );
    let import = |at, name: &str| Some(Bind::Import(at, name.to_owned()));
    let of = |name: &str| file.binds.get(name).cloned();
    assert_eq!(of("B"), import(0, "B"));
    assert_eq!(of("D"), import(0, "C"));
    assert_eq!(of("g"), import(1, ""));
    assert_eq!(of("I"), import(2, "I"));
    for own in ["J", "K", "L", "M", "n", "O", "R"] {
        assert_eq!(of(own), Some(Bind::Own), "{own}");
    }
    assert_eq!((of("T"), of("C")), (None, None));
}

#[test]
fn a_quiet_file_has_only_a_docstring_imports_and_dunder_names() {
    for quiet in [
        "",
        "\"\"\"Text.\"\"\"\n",
        "# c\nfrom a import b\n__all__ = ['b']\n__version__ = '1'\n",
        "if TYPE_CHECKING:\n    from a import b\nelse:\n    import c\n",
        "try:\n    import a\nexcept ImportError:\n    pass\n",
    ] {
        assert!(read(quiet).quiet, "{quiet:?}");
    }
    for code in [
        "A = 1\n",
        "import a\na.b()\n",
        "def f(): pass\n",
        "\"\"\"T\"\"\"\n\"x\"\n",
    ] {
        assert!(!read(code).quiet, "{code:?}");
    }
    let all = |text| read(text).all;
    assert_eq!(
        all("__all__ = ['a', \"b\"]\n"),
        Some(vec!["a".into(), "b".into()])
    );
    assert_eq!(all("__all__ = ['a'] + b\n"), None);
}

#[test]
fn an_error_hides_only_itself() {
    let file = read("import a\nx = (1,\nimport b\n");
    assert!(file.partial);
    assert_eq!(file.imports[0].module, "a");
    let file = read("def f(:\n    pass\nimport b\n");
    assert!(file.partial);
    let lazy = read("lazy import json\nlazy from a import b\n");
    assert!(!lazy.partial);
    assert_eq!(lazy.imports.len(), 2);
    let default = read("class C[T = int]:\n    pass\nimport a\n");
    assert!(!default.partial);
    assert_eq!(default.imports.len(), 1);
}

#[test]
fn what_a_file_makes() {
    let made = |text: &str| read(text).made.into_iter().collect::<Vec<_>>();
    assert_eq!(
        made("from fastapi import FastAPI\napp = FastAPI()\n"),
        [Made::FastApi]
    );
    assert_eq!(
        made("import fastapi\napp = fastapi.FastAPI()\n"),
        [Made::FastApi]
    );
    assert_eq!(
        made("from flask import Flask\nclass App(Flask): pass\napp = App()\n"),
        [Made::Flask]
    );
    assert_eq!(
        made("from flask import Flask\n\"\"\"\napp = Flask(__name__)\n\"\"\"\n"),
        []
    );
    assert_eq!(
        made("from fastapi import APIRouter\nr = APIRouter()\n"),
        [Made::Router]
    );
    assert_eq!(
        made("from mcp.server.fastmcp import FastMCP\nm = FastMCP('x')\n"),
        [Made::McpServer]
    );
    assert_eq!(
        made("import gradio as gr\nwith gr.Blocks() as d: pass\nd.launch()\n"),
        [Made::Gradio]
    );
    assert_eq!(
        made("from airflow.sdk import dag\n@dag(schedule='@daily')\ndef d(): pass\n"),
        [Made::Airflow]
    );
    assert_eq!(made("from shop import FastAPI\nFastAPI()\n"), []);
}

#[test]
fn the_description_of_a_docstring() {
    let doc = |text: &str| {
        read(&format!("\"\"\"{text}\"\"\"\n"))
            .doc
            .map(|doc| doc.text)
    };
    assert_eq!(
        doc("Reads orders.\n\n    More.\n    ").as_deref(),
        Some("Reads orders.\n\nMore.")
    );
    assert_eq!(
        doc("requests.auth\n~~~~~~~~~~~~~\n\nThe handlers.").as_deref(),
        Some("The handlers.")
    );
    assert_eq!(doc("====\nTitle\n====\nText.").as_deref(), Some("Text."));
    assert_eq!(
        doc("Does x.\n\nArgs:\n    a: b").as_deref(),
        Some("Does x.")
    );
    assert_eq!(
        doc("Does x.\n\nParameters\n----------\na").as_deref(),
        Some("Does x.")
    );
    assert_eq!(
        doc("Uses :class:`~shop.Order` and :func:`f`.").as_deref(),
        Some("Uses Order and f.")
    );
    assert_eq!(doc("Copyright 2026 Acme. Licensed under MIT."), None);
    assert_eq!(doc("  "), None);
    assert_eq!(read("f\"\"\"x\"\"\"\n").doc, None);
    assert_eq!(
        read("# c\n\nr'''A \\d.'''\n")
            .doc
            .map(|doc| (doc.text, doc.first_line)),
        Some(("A \\d.".into(), 3))
    );
    let class = &read("class A(B, table=True):\n    '''One row.'''\n").classes[0];
    assert_eq!(
        (class.doc.as_ref().map(|d| d.text.as_str()), class.table),
        (Some("One row."), true)
    );
}
