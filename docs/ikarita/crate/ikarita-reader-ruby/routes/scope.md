---
type: Part
title: "module ikarita-reader-ruby::routes::scope"
description: "The scope of a block of routes (27e, \"The routes\"): the path before each route, the folder of the controllers (`module`), the controller of a `controller :x do` or of a resource, the resource around, and the rule of `shallow`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::routes`](../routes.md) › module `ikarita-reader-ruby::routes::scope`

# module `ikarita-reader-ruby::routes::scope`

- Kind: module
- Code: [`crates/reader-ruby/src/routes/scope.rs`](../../../../../crates/reader-ruby/src/routes/scope.rs)

## What it does

> The scope of a block of routes (27e, "The routes"): the path before
> each route, the folder of the controllers (`module`), the controller
> of a `controller :x do` or of a resource, the resource around, and
> the rule of `shallow`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-ruby/src/routes/scope.rs:8`](../../../../../crates/reader-ruby/src/routes/scope.rs#L8)
- [module `ikarita-reader-ruby::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/routes/scope.rs:7`](../../../../../crates/reader-ruby/src/routes/scope.rs#L7)

## Used by

- [module `ikarita-reader-ruby::routes::resources`](resources.md) · approximate · `use` line · [`crates/reader-ruby/src/routes/resources.rs:6`](../../../../../crates/reader-ruby/src/routes/resources.rs#L6)
- [module `ikarita-reader-ruby::routes::verbs`](verbs.md) · approximate · `use` line · [`crates/reader-ruby/src/routes/verbs.rs:4`](../../../../../crates/reader-ruby/src/routes/verbs.rs#L4)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  crate__ikarita_reader_ruby__routes__resources["module resources"]
  crate__ikarita_reader_ruby__routes__scope["module scope"]:::this
  crate__ikarita_reader_ruby__routes__verbs["module verbs"]
  crate__ikarita_reader_ruby__routes__resources -.-> crate__ikarita_reader_ruby__routes__scope
  crate__ikarita_reader_ruby__routes__scope -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__routes__scope -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__routes__verbs -.-> crate__ikarita_reader_ruby__routes__scope
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
