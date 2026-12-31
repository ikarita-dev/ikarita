---
type: Part
title: "module ikarita-reader-python::request::ways"
description: "The ways in (33k, D1140): the file that puts an address in an app, and the programs of the repository that start this app."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../request.md) › module `ikarita-reader-python::request::ways`

# module `ikarita-reader-python::request::ways`

- Kind: module
- Code: [`crates/reader-python/src/request/ways.rs`](../../../../../crates/reader-python/src/request/ways.rs)

## What it does

> The ways in (33k, D1140): the file that puts an address in an app, and the
> programs of the repository that start this app.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-python/src/request/ways.rs:6`](../../../../../crates/reader-python/src/request/ways.rs#L6)
- [module `ikarita-reader-python::look`](../look.md) · approximate · `use` line · [`crates/reader-python/src/request/ways.rs:10`](../../../../../crates/reader-python/src/request/ways.rs#L10)
- [module `ikarita-reader-python::request::code`](code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/ways.rs:8`](../../../../../crates/reader-python/src/request/ways.rs#L8)
- [module `ikarita-reader-python::request::outline`](outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/ways.rs:9`](../../../../../crates/reader-python/src/request/ways.rs#L9)
- [module `ikarita-reader-python::routes`](../routes.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/request/ways.rs:12`](../../../../../crates/reader-python/src/request/ways.rs#L12)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::request::answers`](answers.md) · approximate · `use` line · [`crates/reader-python/src/request/answers.rs:10`](../../../../../crates/reader-python/src/request/answers.rs#L10)
- [module `ikarita-reader-python::request::programs`](programs.md) · approximate · `use` line · [`crates/reader-python/src/request/programs.rs:7`](../../../../../crates/reader-python/src/request/programs.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__look["module look"]:::outside
  crate__ikarita_reader_python__request__answers["module answers"]
  crate__ikarita_reader_python__request__code["module code"]
  crate__ikarita_reader_python__request__outline["module outline"]
  crate__ikarita_reader_python__request__programs["module programs"]
  crate__ikarita_reader_python__request__ways["module ways"]:::this
  crate__ikarita_reader_python__routes["module routes"]:::outside
  crate__ikarita_reader_python__request__answers -.-> crate__ikarita_reader_python__request__ways
  crate__ikarita_reader_python__request__programs -.-> crate__ikarita_reader_python__request__ways
  crate__ikarita_reader_python__request__ways -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__ways -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__request__ways -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__ways -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__ways -.-> crate__ikarita_reader_python__routes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
