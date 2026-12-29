---
type: Part
title: "module ikarita-reader-python::describe"
description: "Takes the description of a Python part from its docstring or its manifest, and drops a text that only repeats a name."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-python`](../ikarita-reader-python.md) › module `ikarita-reader-python::describe`

# module `ikarita-reader-python::describe`

- Kind: module
- Code: [`crates/reader-python/src/describe.rs`](../../../../crates/reader-python/src/describe.rs)

## What it does

> Takes the description of a Python part from its docstring or its manifest, and drops a text that only repeats a name.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/describe.rs:1`](../../../../crates/reader-python/src/describe.rs#L1)
- [module `ikarita-reader-python::manifest`](manifest.md) · approximate · `use` line · [`crates/reader-python/src/describe.rs:3`](../../../../crates/reader-python/src/describe.rs#L3)
- [module `ikarita-reader-python::parse`](parse.md) · approximate · `use` line · [`crates/reader-python/src/describe.rs:4`](../../../../crates/reader-python/src/describe.rs#L4)
- [module `ikarita-reader-python::paths`](paths.md) · approximate · `use` line · [`crates/reader-python/src/describe.rs:5`](../../../../crates/reader-python/src/describe.rs#L5)

Indirect: 9 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::parts`](parts.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parts.rs:9`](../../../../crates/reader-python/src/parts.rs#L9)
- [module `ikarita-reader-python::request`](request.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/request/schema.rs:12`](../../../../crates/reader-python/src/request/schema.rs#L12)

Indirect: 24 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__describe["module describe"]:::this
  crate__ikarita_reader_python__manifest["module manifest"]
  crate__ikarita_reader_python__parse["module parse"]
  crate__ikarita_reader_python__parts["module parts"]
  crate__ikarita_reader_python__paths["module paths"]
  crate__ikarita_reader_python__request["module request"]
  crate__ikarita_reader_python__describe -.-> crate__ikarita_model
  crate__ikarita_reader_python__describe -.-> crate__ikarita_reader_python__manifest
  crate__ikarita_reader_python__describe -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__describe -.-> crate__ikarita_reader_python__paths
  crate__ikarita_reader_python__parts -.-> crate__ikarita_reader_python__describe
  crate__ikarita_reader_python__request -.-> crate__ikarita_reader_python__describe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
