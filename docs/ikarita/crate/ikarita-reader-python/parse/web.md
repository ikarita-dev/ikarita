---
type: Part
title: "module ikarita-reader-python::parse::web"
description: "Takes the decorators and the calls that add a route, a command or a tool, and the calls that show a template."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::web`

# module `ikarita-reader-python::parse::web`

- Kind: module
- Code: [`crates/reader-python/src/parse/web.rs`](../../../../../crates/reader-python/src/parse/web.rs)

## What it does

> Takes the decorators and the calls that add a route, a command or a tool, and the calls that show a template.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 745d826. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse::expr`](expr.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/web.rs:4`](../../../../../crates/reader-python/src/parse/web.rs#L4)
- [module `ikarita-reader-python::parse::returns`](returns.md) · approximate · path in the code · [`crates/reader-python/src/parse/web.rs:156`](../../../../../crates/reader-python/src/parse/web.rs#L156)
- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-python/src/parse/web.rs:5`](../../../../../crates/reader-python/src/parse/web.rs#L5)

Indirect: 17 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::parse::classes`](classes.md) · approximate · `use` line · [`crates/reader-python/src/parse/classes.rs:9`](../../../../../crates/reader-python/src/parse/classes.rs#L9)
- [module `ikarita-reader-python::parse::sets`](sets.md) · approximate · `use` line · [`crates/reader-python/src/parse/sets.rs:5`](../../../../../crates/reader-python/src/parse/sets.rs#L5)
- [module `ikarita-reader-python::parse::top`](top.md) · approximate · `use` line · [`crates/reader-python/src/parse/top.rs:8`](../../../../../crates/reader-python/src/parse/top.rs#L8)
- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · path in the code · [`crates/reader-python/src/parse/walk.rs:68`](../../../../../crates/reader-python/src/parse/walk.rs#L68)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__classes["module classes"]
  crate__ikarita_reader_python__parse__expr["module expr"]
  crate__ikarita_reader_python__parse__returns["module returns"]
  crate__ikarita_reader_python__parse__sets["module sets"]
  crate__ikarita_reader_python__parse__top["module top"]
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__parse__web["module web"]:::this
  crate__ikarita_reader_python__parse__classes -.-> crate__ikarita_reader_python__parse__web
  crate__ikarita_reader_python__parse__sets -.-> crate__ikarita_reader_python__parse__web
  crate__ikarita_reader_python__parse__top -.-> crate__ikarita_reader_python__parse__web
  crate__ikarita_reader_python__parse__walk -.-> crate__ikarita_reader_python__parse__web
  crate__ikarita_reader_python__parse__web -.-> crate__ikarita_reader_python__parse__expr
  crate__ikarita_reader_python__parse__web -.-> crate__ikarita_reader_python__parse__returns
  crate__ikarita_reader_python__parse__web -.-> crate__ikarita_reader_python__parse__walk
  classDef this stroke-width:3px
```
