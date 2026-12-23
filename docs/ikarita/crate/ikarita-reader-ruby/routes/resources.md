---
type: Part
title: "module ikarita-reader-ruby::routes::resources"
description: "`resources :x` and `resource :x` (27e, \"The routes\"): the seven actions of Rails with `only:` and `except:`, the options `controller:`, `path:`, `param:`, `module:`, `shallow:` and `concerns:`, and the block of nested routes."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::routes`](../routes.md) › module `ikarita-reader-ruby::routes::resources`

# module `ikarita-reader-ruby::routes::resources`

- Kind: module
- Code: [`crates/reader-ruby/src/routes/resources.rs`](../../../../../crates/reader-ruby/src/routes/resources.rs)

## What it does

> `resources :x` and `resource :x` (27e, "The routes"): the seven
> actions of Rails with `only:` and `except:`, the options `controller:`,
> `path:`, `param:`, `module:`, `shallow:` and `concerns:`, and the
> block of nested routes.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-ruby::parse`](../parse.md) · approximate · `use` line · [`crates/reader-ruby/src/routes/resources.rs:8`](../../../../../crates/reader-ruby/src/routes/resources.rs#L8)
- [module `ikarita-reader-ruby::routes::scope`](scope.md) · approximate · `use` line · [`crates/reader-ruby/src/routes/resources.rs:6`](../../../../../crates/reader-ruby/src/routes/resources.rs#L6)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  crate__ikarita_reader_ruby__routes__resources["module resources"]:::this
  crate__ikarita_reader_ruby__routes__scope["module scope"]
  crate__ikarita_reader_ruby__routes__resources -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__routes__resources -.-> crate__ikarita_reader_ruby__routes__scope
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
