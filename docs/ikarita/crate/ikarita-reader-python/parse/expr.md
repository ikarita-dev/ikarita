---
type: Part
title: "module ikarita-reader-python::parse::expr"
description: "Reads an expression of the code as a small tree: a text, a name, a join, a list or a call."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::expr`

# module `ikarita-reader-python::parse::expr`

- Kind: module
- Code: [`crates/reader-python/src/parse/expr.rs`](../../../../../crates/reader-python/src/parse/expr.rs)

## What it does

> Reads an expression of the code as a small tree: a text, a name, a join, a list or a call.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 745d826. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-python/src/parse/expr.rs:7`](../../../../../crates/reader-python/src/parse/expr.rs#L7)
- [module `ikarita-reader-python::parse::names`](names.md) · approximate · `use` line · [`crates/reader-python/src/parse/expr.rs:4`](../../../../../crates/reader-python/src/parse/expr.rs#L4)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-python::parse::classes`](classes.md) · approximate · `use` line · [`crates/reader-python/src/parse/classes.rs:7`](../../../../../crates/reader-python/src/parse/classes.rs#L7)
- [module `ikarita-reader-python::parse::jobs`](jobs.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/jobs.rs:4`](../../../../../crates/reader-python/src/parse/jobs.rs#L4)
- [module `ikarita-reader-python::parse::sets`](sets.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/sets.rs:3`](../../../../../crates/reader-python/src/parse/sets.rs#L3)
- [module `ikarita-reader-python::parse::top`](top.md) · approximate · `use` line · [`crates/reader-python/src/parse/top.rs:5`](../../../../../crates/reader-python/src/parse/top.rs#L5)
- [module `ikarita-reader-python::parse::web`](web.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/web.rs:4`](../../../../../crates/reader-python/src/parse/web.rs#L4)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__parse__classes["module classes"]
  crate__ikarita_reader_python__parse__expr["module expr"]:::this
  crate__ikarita_reader_python__parse__jobs["module jobs"]
  crate__ikarita_reader_python__parse__names["module names"]
  crate__ikarita_reader_python__parse__sets["module sets"]
  crate__ikarita_reader_python__parse__top["module top"]
  crate__ikarita_reader_python__parse__web["module web"]
  crate__ikarita_reader_python__parse__classes -.-> crate__ikarita_reader_python__parse__expr
  crate__ikarita_reader_python__parse__expr -.-> crate__ikarita_model
  crate__ikarita_reader_python__parse__expr -.-> crate__ikarita_reader_python__parse__names
  crate__ikarita_reader_python__parse__jobs -.-> crate__ikarita_reader_python__parse__expr
  crate__ikarita_reader_python__parse__sets -.-> crate__ikarita_reader_python__parse__expr
  crate__ikarita_reader_python__parse__top -.-> crate__ikarita_reader_python__parse__expr
  crate__ikarita_reader_python__parse__web -.-> crate__ikarita_reader_python__parse__expr
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
