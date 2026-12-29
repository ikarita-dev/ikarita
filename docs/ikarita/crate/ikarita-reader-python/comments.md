---
type: Part
title: "module ikarita-reader-python::comments"
description: "Finds the comments and the docstrings of a Python file, so that a new text is no change of the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-python`](../ikarita-reader-python.md) › module `ikarita-reader-python::comments`

# module `ikarita-reader-python::comments`

- Kind: module
- Code: [`crates/reader-python/src/comments.rs`](../../../../crates/reader-python/src/comments.rs)

## What it does

> Finds the comments and the docstrings of a Python file, so that a new text is no change of the code.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-python/src/comments.rs:1`](../../../../crates/reader-python/src/comments.rs#L1)
- [module `ikarita-reader-python::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/comments.rs:4`](../../../../crates/reader-python/src/comments.rs#L4)

Indirect: 12 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__comments["module comments"]:::this
  crate__ikarita_reader_python__parse["module parse"]
  crate__ikarita_reader_python__comments -.-> crate__ikarita_model
  crate__ikarita_reader_python__comments -.-> crate__ikarita_reader_python__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
