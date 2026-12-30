---
type: Part
title: "module ikarita-reader-python::routes::lists"
description: "Says which routes a list of Django has at the end of its file, so that no address is on the map two times or below a false start."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::routes`](../routes.md) › module `ikarita-reader-python::routes::lists`

# module `ikarita-reader-python::routes::lists`

- Kind: module
- Code: [`crates/reader-python/src/routes/lists.rs`](../../../../../crates/reader-python/src/routes/lists.rs)

## What it does

> Says which routes a list of Django has at the end of its file, so that no address is on the map two times or below a false start.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit 9b29639.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::entries`](../entries.md) · approximate · `use` line · [`crates/reader-python/src/routes/lists.rs:2`](../../../../../crates/reader-python/src/routes/lists.rs#L2)
- [module `ikarita-reader-python::look`](../look.md) · approximate · `use` line · [`crates/reader-python/src/routes/lists.rs:3`](../../../../../crates/reader-python/src/routes/lists.rs#L3)
- [module `ikarita-reader-python::parse`](../parse.md) · approximate · `use` line · [`crates/reader-python/src/routes/lists.rs:4`](../../../../../crates/reader-python/src/routes/lists.rs#L4)
- [module `ikarita-reader-python::resolve`](../resolve.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/routes/lists.rs:5`](../../../../../crates/reader-python/src/routes/lists.rs#L5)
- [module `ikarita-reader-python::routes::django`](django.md) · approximate · `use` line · [`crates/reader-python/src/routes/lists.rs:1`](../../../../../crates/reader-python/src/routes/lists.rs#L1)

Indirect: 6 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::routes::django`](django.md) · approximate · `use` line · [`crates/reader-python/src/routes/django.rs:7`](../../../../../crates/reader-python/src/routes/django.rs#L7)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__entries["module entries"]:::outside
  crate__ikarita_reader_python__look["module look"]:::outside
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__resolve["module resolve"]:::outside
  crate__ikarita_reader_python__routes__django["module django"]
  crate__ikarita_reader_python__routes__lists["module lists"]:::this
  crate__ikarita_reader_python__routes__django -.-> crate__ikarita_reader_python__routes__lists
  crate__ikarita_reader_python__routes__lists -.-> crate__ikarita_reader_python__entries
  crate__ikarita_reader_python__routes__lists -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__routes__lists -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__routes__lists -.-> crate__ikarita_reader_python__resolve
  crate__ikarita_reader_python__routes__lists -.-> crate__ikarita_reader_python__routes__django
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
