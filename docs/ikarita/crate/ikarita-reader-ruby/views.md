---
type: Part
title: "module ikarita-reader-ruby::views"
description: "The views of a Rails app as pages (27e, \"The views as pages\"; D416): each template `app/views/<folder>/<name>.<handler>` whose folder names a kept controller or mailer file is a page of that file."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::views`

# module `ikarita-reader-ruby::views`

- Kind: module
- Code: [`crates/reader-ruby/src/views.rs`](../../../../crates/reader-ruby/src/views.rs)

## What it does

> The views of a Rails app as pages (27e, "The views as pages"; D416):
> each template `app/views/<folder>/<name>.<handler>` whose folder names
> a kept controller or mailer file is a page of that file. A partial
> (`_form`) and a layout are no page, and the content of a template is
> not read.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/views.rs:9`](../../../../crates/reader-ruby/src/views.rs#L9)
- [module `ikarita-reader-ruby::paths`](paths.md) · approximate · `use` line · [`crates/reader-ruby/src/views.rs:11`](../../../../crates/reader-ruby/src/views.rs#L11)

## Used by

- [module `ikarita-reader-ruby::entry_points`](entry_points.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/entry_points.rs:24`](../../../../crates/reader-ruby/src/entry_points.rs#L24)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__entry_Upoints["module entry_points"]
  crate__ikarita_reader_ruby__paths["module paths"]
  crate__ikarita_reader_ruby__views["module views"]:::this
  crate__ikarita_reader_ruby__entry_Upoints -.-> crate__ikarita_reader_ruby__views
  crate__ikarita_reader_ruby__views -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__views -.-> crate__ikarita_reader_ruby__paths
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
