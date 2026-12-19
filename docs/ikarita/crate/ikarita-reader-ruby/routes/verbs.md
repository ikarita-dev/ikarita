---
type: Part
title: "module ikarita-reader-ruby::routes::verbs"
description: "The calls of one route (27e, \"The routes\"): `get`, `post`, `patch`, `put`, `delete`, `match`, `root` and `mount`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::routes`](../routes.md) › module `ikarita-reader-ruby::routes::verbs`

# module `ikarita-reader-ruby::routes::verbs`

- Kind: module
- Code: [`crates/reader-ruby/src/routes/verbs.rs`](../../../../../crates/reader-ruby/src/routes/verbs.rs)

## What it does

> The calls of one route (27e, "The routes"): `get`, `post`, `patch`,
> `put`, `delete`, `match`, `root` and `mount`.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-ruby::entries`](../entries.md) · approximate · `use` line · [`crates/reader-ruby/src/routes/verbs.rs:6`](../../../../../crates/reader-ruby/src/routes/verbs.rs#L6)
- [module `ikarita-reader-ruby::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/routes/verbs.rs:7`](../../../../../crates/reader-ruby/src/routes/verbs.rs#L7)
- [module `ikarita-reader-ruby::routes::scope`](scope.md) · approximate · `use` line · [`crates/reader-ruby/src/routes/verbs.rs:4`](../../../../../crates/reader-ruby/src/routes/verbs.rs#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__entries["module entries"]:::outside
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  crate__ikarita_reader_ruby__routes__scope["module scope"]
  crate__ikarita_reader_ruby__routes__verbs["module verbs"]:::this
  crate__ikarita_reader_ruby__routes__verbs -.-> crate__ikarita_reader_ruby__entries
  crate__ikarita_reader_ruby__routes__verbs -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__routes__verbs -.-> crate__ikarita_reader_ruby__routes__scope
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
