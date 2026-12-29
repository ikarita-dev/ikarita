---
type: Part
title: "module ikarita-reader-python::keep"
description: "Decides which Python files are on the map, and why each other one is left out: tests, migrations, virtual environments, scripts, generated code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-python`](../ikarita-reader-python.md) › module `ikarita-reader-python::keep`

# module `ikarita-reader-python::keep`

- Kind: module
- Code: [`crates/reader-python/src/keep.rs`](../../../../crates/reader-python/src/keep.rs)

## What it does

> Decides which Python files are on the map, and why each other one is left out: tests, migrations, virtual environments, scripts, generated code.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/keep.rs:3`](../../../../crates/reader-python/src/keep.rs#L3)
- [module `ikarita-reader-python::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/keep.rs:5`](../../../../crates/reader-python/src/keep.rs#L5)
- [module `ikarita-reader-python::paths`](paths.md) · approximate · `use` line · [`crates/reader-python/src/keep.rs:7`](../../../../crates/reader-python/src/keep.rs#L7)

Indirect: 10 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::apps`](apps.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/apps.rs:5`](../../../../crates/reader-python/src/apps.rs#L5)
- [module `ikarita-reader-python::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/facts.rs:9`](../../../../crates/reader-python/src/facts.rs#L9)
- [module `ikarita-reader-python::parts`](parts.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parts.rs:10`](../../../../crates/reader-python/src/parts.rs#L10)
- [module `ikarita-reader-python::reads`](reads.md) · approximate · `use` line · [`crates/reader-python/src/reads.rs:5`](../../../../crates/reader-python/src/reads.rs#L5)
- [module `ikarita-reader-python::run`](run.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/run.rs:6`](../../../../crates/reader-python/src/run.rs#L6)

Indirect: 21 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__apps["module apps"]
  crate__ikarita_reader_python__facts["module facts"]
  crate__ikarita_reader_python__keep["module keep"]:::this
  crate__ikarita_reader_python__parts["module parts"]
  crate__ikarita_reader_python__paths["module paths"]
  crate__ikarita_reader_python__reads["module reads"]
  crate__ikarita_reader_python__run["module run"]
  crate__ikarita_reader_python__apps -.-> crate__ikarita_reader_python__keep
  crate__ikarita_reader_python__facts -.-> crate__ikarita_reader_python__keep
  crate__ikarita_reader_python__keep -.-> crate__ikarita_model
  crate__ikarita_reader_python__keep -.-> crate__ikarita_reader_python__apps
  crate__ikarita_reader_python__keep -.-> crate__ikarita_reader_python__paths
  crate__ikarita_reader_python__parts -.-> crate__ikarita_reader_python__keep
  crate__ikarita_reader_python__reads -.-> crate__ikarita_reader_python__keep
  crate__ikarita_reader_python__run -.-> crate__ikarita_reader_python__keep
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
