---
type: Part
title: "module ikarita-reader-ruby::request::steps::follow::above"
description: "What `super` runs (33h): the method with the same name in a module of the class, in a class above, or in a class above one with the module."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-ruby`](../../../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::request`](../../../request.md) › [module `ikarita-reader-ruby::request::steps`](../../steps.md) › [module `ikarita-reader-ruby::request::steps::follow`](../follow.md) › module `ikarita-reader-ruby::request::steps::follow::above`

# module `ikarita-reader-ruby::request::steps::follow::above`

- Kind: module
- Code: [`crates/reader-ruby/src/request/steps/follow/above.rs`](../../../../../../../crates/reader-ruby/src/request/steps/follow/above.rs)

## What it does

> What `super` runs (33h): the method with the same name in a module of
> the class, in a class above, or in a class above one with the module.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps/follow/above.rs:4`](../../../../../../../crates/reader-ruby/src/request/steps/follow/above.rs#L4)
- [module `ikarita-reader-ruby::parse`](../../../parse.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/follow/above.rs:8`](../../../../../../../crates/reader-ruby/src/request/steps/follow/above.rs#L8)
- [module `ikarita-reader-ruby::request::steps::classes`](../classes.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/follow/above.rs:6`](../../../../../../../crates/reader-ruby/src/request/steps/follow/above.rs#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  crate__ikarita_reader_ruby__request__steps__classes["module classes"]:::outside
  crate__ikarita_reader_ruby__request__steps__follow__above["module above"]:::this
  crate__ikarita_reader_ruby__request__steps__follow__above -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__request__steps__follow__above -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__request__steps__follow__above -.-> crate__ikarita_reader_ruby__request__steps__classes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
