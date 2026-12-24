---
type: Part
title: "module ikarita-reader-python::pages"
description: "Finds the templates that the code of Django, Flask and FastAPI shows."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-python`](../ikarita-reader-python.md) › module `ikarita-reader-python::pages`

# module `ikarita-reader-python::pages`

- Kind: module
- Code: [`crates/reader-python/src/pages.rs`](../../../../crates/reader-python/src/pages.rs)

## What it does

> Finds the templates that the code of Django, Flask and FastAPI shows.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 594e1da.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-python/src/pages.rs:3`](../../../../crates/reader-python/src/pages.rs#L3)
- [module `ikarita-reader-python::entries`](entries.md) · approximate · `use` line · [`crates/reader-python/src/pages.rs:5`](../../../../crates/reader-python/src/pages.rs#L5)
- [module `ikarita-reader-python::look`](look.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/pages.rs:6`](../../../../crates/reader-python/src/pages.rs#L6)
- [module `ikarita-reader-python::parse`](parse.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-python/src/pages.rs:7`](../../../../crates/reader-python/src/pages.rs#L7)
- [module `ikarita-reader-python::paths`](paths.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/pages.rs:9`](../../../../crates/reader-python/src/pages.rs#L9)
- [module `ikarita-reader-python::routes`](routes.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/pages.rs:11`](../../../../crates/reader-python/src/pages.rs#L11)
- [module `ikarita-reader-python::statics`](statics.md) · approximate · `use` line · [`crates/reader-python/src/pages.rs:12`](../../../../crates/reader-python/src/pages.rs#L12)

Indirect: 10 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::entry_points`](entry_points.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/entry_points.rs:7`](../../../../crates/reader-python/src/entry_points.rs#L7)

Indirect: 1 more part, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 4 related parts outside and 4 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__look["module look"]:::outside
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__paths["module paths"]:::outside
  subgraph crate__ikarita_reader_python__pages ["module pages"]
    crate__ikarita_reader_python__pages__streamlit["module streamlit"]
  end
  crate__ikarita_reader_python__pages__streamlit -.-> crate__ikarita_model
  crate__ikarita_reader_python__pages__streamlit -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__pages__streamlit -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__pages__streamlit -.-> crate__ikarita_reader_python__paths
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::pages::streamlit`](pages/streamlit.md) · Finds the pages of a Streamlit program and their addresses. · uses 4, used by 0
