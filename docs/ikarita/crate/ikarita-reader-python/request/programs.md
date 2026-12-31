---
type: Part
title: "module ikarita-reader-python::request::programs"
description: "The programs of the repository that start an app of FastAPI (33k, D1140): a call of uvicorn or of hypercorn, and a command in a Dockerfile, a Compose file, a `Procfile` or a script."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../request.md) › module `ikarita-reader-python::request::programs`

# module `ikarita-reader-python::request::programs`

- Kind: module
- Code: [`crates/reader-python/src/request/programs.rs`](../../../../../crates/reader-python/src/request/programs.rs)

## What it does

> The programs of the repository that start an app of FastAPI (33k, D1140):
> a call of uvicorn or of hypercorn, and a command in a Dockerfile, a
> Compose file, a `Procfile` or a script.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::paths`](../paths.md) · approximate · `use` line · [`crates/reader-python/src/request/programs.rs:8`](../../../../../crates/reader-python/src/request/programs.rs#L8)
- [module `ikarita-reader-python::request::code`](code.md) · approximate · `use` line · [`crates/reader-python/src/request/programs.rs:5`](../../../../../crates/reader-python/src/request/programs.rs#L5)
- [module `ikarita-reader-python::request::outline`](outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/programs.rs:6`](../../../../../crates/reader-python/src/request/programs.rs#L6)
- [module `ikarita-reader-python::request::ways`](ways.md) · approximate · `use` line · [`crates/reader-python/src/request/programs.rs:7`](../../../../../crates/reader-python/src/request/programs.rs#L7)

Indirect: 6 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__paths["module paths"]:::outside
  crate__ikarita_reader_python__request__code["module code"]
  crate__ikarita_reader_python__request__outline["module outline"]
  crate__ikarita_reader_python__request__programs["module programs"]:::this
  crate__ikarita_reader_python__request__ways["module ways"]
  crate__ikarita_reader_python__request__programs -.-> crate__ikarita_reader_python__paths
  crate__ikarita_reader_python__request__programs -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__programs -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__programs -.-> crate__ikarita_reader_python__request__ways
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
