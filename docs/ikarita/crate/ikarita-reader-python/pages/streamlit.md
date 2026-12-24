---
type: Part
title: "module ikarita-reader-python::pages::streamlit"
description: "Finds the pages of a Streamlit program and their addresses."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::pages`](../pages.md) › module `ikarita-reader-python::pages::streamlit`

# module `ikarita-reader-python::pages::streamlit`

- Kind: module
- Code: [`crates/reader-python/src/pages/streamlit.rs`](../../../../../crates/reader-python/src/pages/streamlit.rs)

## What it does

> Finds the pages of a Streamlit program and their addresses.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 594e1da.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/pages/streamlit.rs:1`](../../../../../crates/reader-python/src/pages/streamlit.rs#L1)
- [module `ikarita-reader-python::look`](../look.md) · approximate · `use` line · [`crates/reader-python/src/pages/streamlit.rs:3`](../../../../../crates/reader-python/src/pages/streamlit.rs#L3)
- [module `ikarita-reader-python::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/pages/streamlit.rs:4`](../../../../../crates/reader-python/src/pages/streamlit.rs#L4)
- [module `ikarita-reader-python::paths`](../paths.md) · approximate · `use` line · [`crates/reader-python/src/pages/streamlit.rs:5`](../../../../../crates/reader-python/src/pages/streamlit.rs#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__look["module look"]:::outside
  crate__ikarita_reader_python__pages__streamlit["module streamlit"]:::this
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__paths["module paths"]:::outside
  crate__ikarita_reader_python__pages__streamlit -.-> crate__ikarita_model
  crate__ikarita_reader_python__pages__streamlit -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__pages__streamlit -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__pages__streamlit -.-> crate__ikarita_reader_python__paths
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
