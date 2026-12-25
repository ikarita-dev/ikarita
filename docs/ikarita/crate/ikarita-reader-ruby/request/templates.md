---
type: Part
title: "module ikarita-reader-ruby::request::templates"
description: "What a view names by a fixed text (33f): the partials that it renders, and the files for the browser that it loads."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::request`](../request.md) › module `ikarita-reader-ruby::request::templates`

# module `ikarita-reader-ruby::request::templates`

- Kind: module
- Code: [`crates/reader-ruby/src/request/templates.rs`](../../../../../crates/reader-ruby/src/request/templates.rs)

## What it does

> What a view names by a fixed text (33f): the partials that it renders,
> and the files for the browser that it loads. The text of a view is read
> line by line; no code runs.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-ruby::apps`](../apps.md) · approximate · `use` line · [`crates/reader-ruby/src/request/templates.rs:7`](../../../../../crates/reader-ruby/src/request/templates.rs#L7)
- [module `ikarita-reader-ruby::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/templates.rs:8`](../../../../../crates/reader-ruby/src/request/templates.rs#L8)
- [module `ikarita-reader-ruby::paths`](../paths.md) · approximate · `use` line · [`crates/reader-ruby/src/request/templates.rs:9`](../../../../../crates/reader-ruby/src/request/templates.rs#L9)
- [module `ikarita-reader-ruby::request::views`](views.md) · approximate · `use` line · [`crates/reader-ruby/src/request/templates.rs:6`](../../../../../crates/reader-ruby/src/request/templates.rs#L6)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::request::lines`](lines.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/lines.rs:13`](../../../../../crates/reader-ruby/src/request/lines.rs#L13)
- [module `ikarita-reader-ruby::request::steps`](steps.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps.rs:9`](../../../../../crates/reader-ruby/src/request/steps.rs#L9)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__apps["module apps"]:::outside
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  crate__ikarita_reader_ruby__paths["module paths"]:::outside
  crate__ikarita_reader_ruby__request__lines["module lines"]
  crate__ikarita_reader_ruby__request__steps["module steps"]
  crate__ikarita_reader_ruby__request__templates["module templates"]:::this
  crate__ikarita_reader_ruby__request__views["module views"]
  crate__ikarita_reader_ruby__request__lines -.-> crate__ikarita_reader_ruby__request__templates
  crate__ikarita_reader_ruby__request__steps -.-> crate__ikarita_reader_ruby__request__templates
  crate__ikarita_reader_ruby__request__templates -.-> crate__ikarita_reader_ruby__apps
  crate__ikarita_reader_ruby__request__templates -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__request__templates -.-> crate__ikarita_reader_ruby__paths
  crate__ikarita_reader_ruby__request__templates -.-> crate__ikarita_reader_ruby__request__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
