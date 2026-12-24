use ikarita_model::CodeParser as _;

use super::{comments, split};
use crate::parse::{PyFile, PyParser};

const BOOK: &str = r###"{
 "cells": [
  {
   "cell_type": "markdown",
   "metadata": {},
   "source": [
    "<img src=\"x.png\">\n",
    "# Loading *data*\n",
    "\n",
    "This lesson reads a table. It is\n",
    "short.\n",
    "## Next"
   ]
  },
  {
   "cell_type": "code",
   "execution_count": 7,
   "outputs": [{"output_type": "stream", "text": ["import secret_module\n", "token=abc123"]}],
   "source": [
    "%matplotlib inline\n",
    "import pandas as pd  # the table\n",
    "from shop import data\n",
    "for x in data:\n",
    "    !echo hi\n",
    "data?\n"
   ]
  },
  {"cell_type": "code", "source": [
    "import broken here\n"
  ]},
  {"cell_type": "code", "source": [
    "%%bash\n",
    "import nothing\n"
  ]},
  {"cell_type": "raw", "source": ["import raw\n"]},
  {"cell_type": "code", "source": [
    "import last"
  ]}
 ],
 "metadata": {"kernelspec": {"language": "python", "name": "python3"}},
 "nbformat": 4
}
"###;

fn read(text: &str) -> Option<PyFile> {
    let mut parser = PyParser::new().expect("a parser");
    let source = parser.source("a.ipynb", text)?.into_owned();
    assert!(split(&source).is_some());
    Some(parser.code(&source))
}

#[test]
fn a_notebook_gives_its_title_and_its_imports_but_no_output() {
    let file = read(BOOK).expect("a notebook");
    let doc = file.doc.as_ref().expect("a title");
    assert_eq!(
        doc.text,
        "Loading *data*\n\nThis lesson reads a table. It is short."
    );
    assert_eq!((doc.first_line, doc.last_line), (8, 11));
    let imports: Vec<(&str, u32)> = file
        .imports
        .iter()
        .map(|import| (import.module.as_str(), import.line))
        .collect();
    // Each one at its line of the JSON file.
    assert_eq!(imports, [("pandas", 21), ("shop", 22), ("last", 37)]);
    assert!(file.partial && !file.foreign);
    let all = serde_json::to_string(&file).expect("a text");
    assert!(!all.contains("secret") && !all.contains("abc123"));
}

#[test]
fn a_notebook_of_another_language_and_a_text_that_is_no_notebook() {
    let other = BOOK.replace("\"language\": \"python\"", "\"language\": \"R\"");
    let file = read(&other).expect("a notebook");
    assert!(file.foreign && file.imports.is_empty());
    for text in ["", "{}", "[]", "{\"cells\": 3}", &BOOK[..400]] {
        assert_eq!(read(text), None, "{text}");
    }
    // A cell on one line has no places.
    let one = r#"{"cells": [{"cell_type": "code", "source": "import a\nimport b"}]}"#;
    let file = read(one).expect("a notebook");
    assert!(file.partial && file.imports.is_empty());
}

#[test]
fn only_the_code_is_in_the_hash() {
    let code = |text: &str| -> String {
        let found = comments(text, crate::comments::comments).expect("a notebook");
        let mut out = text.to_owned();
        for range in found.comments.into_iter().rev() {
            out.replace_range(range, "");
        }
        let lines = out.lines().map(str::trim_end);
        lines
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("|")
    };
    let text = BOOK
        .replace("%matplotlib inline", "x = 1")
        .replace("    !echo hi\\n", "    pass\\n");
    let text = text.replace("data?", "data");
    let first = code(&text);
    assert_eq!(
        first,
        "x = 1|import pandas as pd|from shop import data|for x in data:|data|import broken here|%%bash|import nothing|import last"
    );
    let run = text
        .replace("\"execution_count\": 7", "\"execution_count\": 8")
        .replace("abc123", "def456")
        .replace("Loading", "Reading")
        .replace("  # the table", "");
    assert_eq!(code(&run), first);
    assert_ne!(code(&text.replace("import last", "import first")), first);
}
