---
type: Part
title: "module ikarita-reader-ruby::request::steps::follow::held"
description: "What a name holds (33h): a local name, `@repair`, a helper, or the model that the name suggests."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-ruby`](../../../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::request`](../../../request.md) › [module `ikarita-reader-ruby::request::steps`](../../steps.md) › [module `ikarita-reader-ruby::request::steps::follow`](../follow.md) › module `ikarita-reader-ruby::request::steps::follow::held`

# module `ikarita-reader-ruby::request::steps::follow::held`

- Kind: module
- Code: [`crates/reader-ruby/src/request/steps/follow/held.rs`](../../../../../../../crates/reader-ruby/src/request/steps/follow/held.rs)

## What it does

> What a name holds (33h): a local name, `@repair`, a helper, or the model
> that the name suggests.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps/follow/held.rs:4`](../../../../../../../crates/reader-ruby/src/request/steps/follow/held.rs#L4)
- [module `ikarita-reader-ruby::parse`](../../../parse.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/follow/held.rs:9`](../../../../../../../crates/reader-ruby/src/request/steps/follow/held.rs#L9)
- [module `ikarita-reader-ruby::paths`](../../../paths.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/follow/held.rs:10`](../../../../../../../crates/reader-ruby/src/request/steps/follow/held.rs#L10)
- [module `ikarita-reader-ruby::request::steps::callbacks`](../callbacks.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/follow/held.rs:6`](../../../../../../../crates/reader-ruby/src/request/steps/follow/held.rs#L6)
- [module `ikarita-reader-ruby::request::steps::classes`](../classes.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps/follow/held.rs:7`](../../../../../../../crates/reader-ruby/src/request/steps/follow/held.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  crate__ikarita_reader_ruby__paths["module paths"]:::outside
  crate__ikarita_reader_ruby__request__steps__callbacks["module callbacks"]:::outside
  crate__ikarita_reader_ruby__request__steps__classes["module classes"]:::outside
  crate__ikarita_reader_ruby__request__steps__follow__held["module held"]:::this
  crate__ikarita_reader_ruby__request__steps__follow__held -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__request__steps__follow__held -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__request__steps__follow__held -.-> crate__ikarita_reader_ruby__paths
  crate__ikarita_reader_ruby__request__steps__follow__held -.-> crate__ikarita_reader_ruby__request__steps__callbacks
  crate__ikarita_reader_ruby__request__steps__follow__held -.-> crate__ikarita_reader_ruby__request__steps__classes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
