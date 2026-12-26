---
type: Part
title: "module ikarita-reader-ruby::request::views"
description: "The views of a Rails app by their names (33f): a name of Rails has no format and no handler, and a relative one is looked for in the folder of the controller, then in the folders of the classes above it."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::request`](../request.md) › module `ikarita-reader-ruby::request::views`

# module `ikarita-reader-ruby::request::views`

- Kind: module
- Code: [`crates/reader-ruby/src/request/views.rs`](../../../../../crates/reader-ruby/src/request/views.rs)

## What it does

> The views of a Rails app by their names (33f): a name of Rails has no
> format and no handler, and a relative one is looked for in the folder of
> the controller, then in the folders of the classes above it.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-ruby::apps`](../apps.md) · approximate · `use` line · [`crates/reader-ruby/src/request/views.rs:8`](../../../../../crates/reader-ruby/src/request/views.rs#L8)
- [module `ikarita-reader-ruby::child`](../child.md) · approximate · `use` line · [`crates/reader-ruby/src/request/views.rs:9`](../../../../../crates/reader-ruby/src/request/views.rs#L9)
- [module `ikarita-reader-ruby::index`](../~69ndex.md) · approximate · `use` line · [`crates/reader-ruby/src/request/views.rs:10`](../../../../../crates/reader-ruby/src/request/views.rs#L10)
- [module `ikarita-reader-ruby::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/views.rs:11`](../../../../../crates/reader-ruby/src/request/views.rs#L11)
- [module `ikarita-reader-ruby::paths`](../paths.md) · approximate · `use` line · [`crates/reader-ruby/src/request/views.rs:12`](../../../../../crates/reader-ruby/src/request/views.rs#L12)

## Used by

- [module `ikarita-reader-ruby::request::pages`](pages.md) · approximate · `use` line · [`crates/reader-ruby/src/request/pages.rs:8`](../../../../../crates/reader-ruby/src/request/pages.rs#L8)
- [module `ikarita-reader-ruby::request::steps`](steps.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-ruby/src/request/steps.rs:10`](../../../../../crates/reader-ruby/src/request/steps.rs#L10)
- [module `ikarita-reader-ruby::request::templates`](templates.md) · approximate · `use` line · [`crates/reader-ruby/src/request/templates.rs:6`](../../../../../crates/reader-ruby/src/request/templates.rs#L6)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__apps["module apps"]:::outside
  crate__ikarita_reader_ruby__child["module child"]:::outside
  crate__ikarita_reader_ruby___T69ndex["module index"]:::outside
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  crate__ikarita_reader_ruby__paths["module paths"]:::outside
  crate__ikarita_reader_ruby__request__pages["module pages"]
  crate__ikarita_reader_ruby__request__steps["module steps"]
  crate__ikarita_reader_ruby__request__templates["module templates"]
  crate__ikarita_reader_ruby__request__views["module views"]:::this
  crate__ikarita_reader_ruby__request__pages -.-> crate__ikarita_reader_ruby__request__views
  crate__ikarita_reader_ruby__request__steps -.-> crate__ikarita_reader_ruby__request__views
  crate__ikarita_reader_ruby__request__templates -.-> crate__ikarita_reader_ruby__request__views
  crate__ikarita_reader_ruby__request__views -.-> crate__ikarita_reader_ruby__apps
  crate__ikarita_reader_ruby__request__views -.-> crate__ikarita_reader_ruby__child
  crate__ikarita_reader_ruby__request__views -.-> crate__ikarita_reader_ruby___T69ndex
  crate__ikarita_reader_ruby__request__views -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__request__views -.-> crate__ikarita_reader_ruby__paths
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
