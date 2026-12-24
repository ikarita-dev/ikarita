---
type: Part
title: "module ikarita-reader-python::parse::jobs"
description: "Finds the schedules in the code of a file, with the time as the code writes it."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::jobs`

# module `ikarita-reader-python::parse::jobs`

- Kind: module
- Code: [`crates/reader-python/src/parse/jobs.rs`](../../../../../crates/reader-python/src/parse/jobs.rs)

## What it does

> Finds the schedules in the code of a file, with the time as the code writes it.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 6437d7a. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse::expr`](expr.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/jobs.rs:4`](../../../../../crates/reader-python/src/parse/jobs.rs#L4)
- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-python/src/parse/jobs.rs:5`](../../../../../crates/reader-python/src/parse/jobs.rs#L5)

Indirect: 19 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__expr["module expr"]
  crate__ikarita_reader_python__parse__jobs["module jobs"]:::this
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__parse__jobs -.-> crate__ikarita_reader_python__parse__expr
  crate__ikarita_reader_python__parse__jobs -.-> crate__ikarita_reader_python__parse__walk
  classDef this stroke-width:3px
```
