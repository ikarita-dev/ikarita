---
type: Part
title: "module ikarita-reader-ruby::request::steps::shown"
description: "The views that the code shows (33h), from the method that shows each one."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-ruby`](../../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::request`](../../request.md) › [module `ikarita-reader-ruby::request::steps`](../steps.md) › module `ikarita-reader-ruby::request::steps::shown`

# module `ikarita-reader-ruby::request::steps::shown`

- Kind: module
- Code: [`crates/reader-ruby/src/request/steps/shown.rs`](../../../../../../crates/reader-ruby/src/request/steps/shown.rs)

## What it does

> The views that the code shows (33h), from the method that shows each one.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps/shown.rs:3`](../../../../../../crates/reader-ruby/src/request/steps/shown.rs#L3)
- [module `ikarita-reader-ruby::request::steps::follow`](follow.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/shown.rs:7`](../../../../../../crates/reader-ruby/src/request/steps/shown.rs#L7)

Indirect: 8 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__request__steps__follow["module follow"]
  crate__ikarita_reader_ruby__request__steps__shown["module shown"]:::this
  crate__ikarita_reader_ruby__request__steps__shown -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__request__steps__shown -.-> crate__ikarita_reader_ruby__request__steps__follow
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
