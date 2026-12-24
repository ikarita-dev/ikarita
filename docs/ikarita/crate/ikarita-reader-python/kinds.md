---
type: Part
title: "module ikarita-reader-python::kinds"
description: "Declares the kinds of the Python parts: the App, the folder and the file."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-python`](../ikarita-reader-python.md) › module `ikarita-reader-python::kinds`

# module `ikarita-reader-python::kinds`

- Kind: module
- Code: [`crates/reader-python/src/kinds.rs`](../../../../crates/reader-python/src/kinds.rs)

## What it does

> Declares the kinds of the Python parts: the App, the folder and the file.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/kinds.rs:1`](../../../../crates/reader-python/src/kinds.rs#L1)

## Used by

- [module `ikarita-reader-python::facts`](facts.md) · approximate · `use` line · [`crates/reader-python/src/facts.rs:10`](../../../../crates/reader-python/src/facts.rs#L10)
- [module `ikarita-reader-python::jobs`](jobs.md) · approximate · `use` line · [`crates/reader-python/src/jobs.rs:9`](../../../../crates/reader-python/src/jobs.rs#L9)
- [module `ikarita-reader-python::lines`](lines.md) · approximate · `use` line · [`crates/reader-python/src/lines.rs:7`](../../../../crates/reader-python/src/lines.rs#L7)
- [module `ikarita-reader-python::parts`](parts.md) · approximate · `use` line · [`crates/reader-python/src/parts.rs:11`](../../../../crates/reader-python/src/parts.rs#L11)
- [module `ikarita-reader-python::services`](services.md) · approximate · `use` line · [`crates/reader-python/src/services.rs:10`](../../../../crates/reader-python/src/services.rs#L10)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__facts["module facts"]
  crate__ikarita_reader_python__jobs["module jobs"]
  crate__ikarita_reader_python__kinds["module kinds"]:::this
  crate__ikarita_reader_python__lines["module lines"]
  crate__ikarita_reader_python__parts["module parts"]
  crate__ikarita_reader_python__services["module services"]
  crate__ikarita_reader_python__facts -.-> crate__ikarita_reader_python__kinds
  crate__ikarita_reader_python__jobs -.-> crate__ikarita_reader_python__kinds
  crate__ikarita_reader_python__kinds -.-> crate__ikarita_model
  crate__ikarita_reader_python__lines -.-> crate__ikarita_reader_python__kinds
  crate__ikarita_reader_python__parts -.-> crate__ikarita_reader_python__kinds
  crate__ikarita_reader_python__services -.-> crate__ikarita_reader_python__kinds
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
