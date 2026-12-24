---
type: Part
title: "module ikarita-reader-python::parse::sets"
description: "Takes the values that a route, a command or a tool can need: an app, a router, a prefix, a list of routes."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::sets`

# module `ikarita-reader-python::parse::sets`

- Kind: module
- Code: [`crates/reader-python/src/parse/sets.rs`](../../../../../crates/reader-python/src/parse/sets.rs)

## What it does

> Takes the values that a route, a command or a tool can need: an app, a router, a prefix, a list of routes.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 745d826. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse::expr`](expr.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/sets.rs:3`](../../../../../crates/reader-python/src/parse/sets.rs#L3)
- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-python/src/parse/sets.rs:4`](../../../../../crates/reader-python/src/parse/sets.rs#L4)
- [module `ikarita-reader-python::parse::web`](web.md) · approximate · `use` line · [`crates/reader-python/src/parse/sets.rs:5`](../../../../../crates/reader-python/src/parse/sets.rs#L5)

Indirect: 13 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__expr["module expr"]
  crate__ikarita_reader_python__parse__sets["module sets"]:::this
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__parse__web["module web"]
  crate__ikarita_reader_python__parse__sets -.-> crate__ikarita_reader_python__parse__expr
  crate__ikarita_reader_python__parse__sets -.-> crate__ikarita_reader_python__parse__walk
  crate__ikarita_reader_python__parse__sets -.-> crate__ikarita_reader_python__parse__web
  classDef this stroke-width:3px
```
