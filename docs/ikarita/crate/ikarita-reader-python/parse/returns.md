---
type: Part
title: "module ikarita-reader-python::parse::returns"
description: "Finds the parameter at the end of each value of a small function, so that the end of a path stays known."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::returns`

# module `ikarita-reader-python::parse::returns`

- Kind: module
- Code: [`crates/reader-python/src/parse/returns.rs`](../../../../../crates/reader-python/src/parse/returns.rs)

## What it does

> Finds the parameter at the end of each value of a small function, so that the end of a path stays known.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit e8ccc4c. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse::collect`](collect.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/returns.rs:3`](../../../../../crates/reader-python/src/parse/returns.rs#L3)
- [module `ikarita-reader-python::parse::nodes`](nodes.md) · approximate · `use` line · [`crates/reader-python/src/parse/returns.rs:4`](../../../../../crates/reader-python/src/parse/returns.rs#L4)

## Used by

- [module `ikarita-reader-python::parse::web`](web.md) · approximate · path in the code · [`crates/reader-python/src/parse/web.rs:156`](../../../../../crates/reader-python/src/parse/web.rs#L156)

Indirect: 6 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__collect["module collect"]
  crate__ikarita_reader_python__parse__nodes["module nodes"]
  crate__ikarita_reader_python__parse__returns["module returns"]:::this
  crate__ikarita_reader_python__parse__web["module web"]
  crate__ikarita_reader_python__parse__returns -.-> crate__ikarita_reader_python__parse__collect
  crate__ikarita_reader_python__parse__returns -.-> crate__ikarita_reader_python__parse__nodes
  crate__ikarita_reader_python__parse__web -.-> crate__ikarita_reader_python__parse__returns
  classDef this stroke-width:3px
```
