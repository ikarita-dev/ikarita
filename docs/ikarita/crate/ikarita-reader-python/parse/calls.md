---
type: Part
title: "module ikarita-reader-python::parse::calls"
description: "Takes from each call what it makes or names: a web app, a served folder, a dynamic import, a service of AWS, a model of Hugging Face."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::calls`

# module `ikarita-reader-python::parse::calls`

- Kind: module
- Code: [`crates/reader-python/src/parse/calls.rs`](../../../../../crates/reader-python/src/parse/calls.rs)

## What it does

> Takes from each call what it makes or names: a web app, a served folder, a dynamic import, a service of AWS, a model of Hugging Face.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse::databases`](databases.md) · approximate · path in the code · [`crates/reader-python/src/parse/calls.rs:52`](../../../../../crates/reader-python/src/parse/calls.rs#L52)
- [module `ikarita-reader-python::parse::path`](path.md) · approximate · `use` line · [`crates/reader-python/src/parse/calls.rs:3`](../../../../../crates/reader-python/src/parse/calls.rs#L3)
- [module `ikarita-reader-python::parse::refs`](refs.md) · approximate · path in the code · [`crates/reader-python/src/parse/calls.rs:55`](../../../../../crates/reader-python/src/parse/calls.rs#L55)
- [module `ikarita-reader-python::parse::setup`](setup.md) · approximate · path in the code · [`crates/reader-python/src/parse/calls.rs:127`](../../../../../crates/reader-python/src/parse/calls.rs#L127)
- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-python/src/parse/calls.rs:4`](../../../../../crates/reader-python/src/parse/calls.rs#L4)

Indirect: 15 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__calls["module calls"]:::this
  crate__ikarita_reader_python__parse__databases["module databases"]
  crate__ikarita_reader_python__parse__path["module path"]
  crate__ikarita_reader_python__parse__refs["module refs"]
  crate__ikarita_reader_python__parse__setup["module setup"]
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__parse__calls -.-> crate__ikarita_reader_python__parse__databases
  crate__ikarita_reader_python__parse__calls -.-> crate__ikarita_reader_python__parse__path
  crate__ikarita_reader_python__parse__calls -.-> crate__ikarita_reader_python__parse__refs
  crate__ikarita_reader_python__parse__calls -.-> crate__ikarita_reader_python__parse__setup
  crate__ikarita_reader_python__parse__calls -.-> crate__ikarita_reader_python__parse__walk
  classDef this stroke-width:3px
```
