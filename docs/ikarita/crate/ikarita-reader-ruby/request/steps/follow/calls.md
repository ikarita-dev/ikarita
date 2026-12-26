---
type: Part
title: "module ikarita-reader-ruby::request::steps::follow::calls"
description: "What a call does on a value (33h): the method that runs, the events of a record, and the value that the call gives."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-ruby`](../../../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::request`](../../../request.md) › [module `ikarita-reader-ruby::request::steps`](../../steps.md) › [module `ikarita-reader-ruby::request::steps::follow`](../follow.md) › module `ikarita-reader-ruby::request::steps::follow::calls`

# module `ikarita-reader-ruby::request::steps::follow::calls`

- Kind: module
- Code: [`crates/reader-ruby/src/request/steps/follow/calls.rs`](../../../../../../../crates/reader-ruby/src/request/steps/follow/calls.rs)

## What it does

> What a call does on a value (33h): the method that runs, the events of a
> record, and the value that the call gives.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps/follow/calls.rs:4`](../../../../../../../crates/reader-ruby/src/request/steps/follow/calls.rs#L4)
- [module `ikarita-reader-ruby::parse`](../../../parse.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps/follow/calls.rs:10`](../../../../../../../crates/reader-ruby/src/request/steps/follow/calls.rs#L10)
- [module `ikarita-reader-ruby::request::steps::classes`](../classes.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps/follow/calls.rs:6`](../../../../../../../crates/reader-ruby/src/request/steps/follow/calls.rs#L6)
- [module `ikarita-reader-ruby::request::steps::names`](../names.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps/follow/calls.rs:7`](../../../../../../../crates/reader-ruby/src/request/steps/follow/calls.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  crate__ikarita_reader_ruby__request__steps__classes["module classes"]:::outside
  crate__ikarita_reader_ruby__request__steps__follow__calls["module calls"]:::this
  crate__ikarita_reader_ruby__request__steps__names["module names"]:::outside
  crate__ikarita_reader_ruby__request__steps__follow__calls -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__request__steps__follow__calls -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__request__steps__follow__calls -.-> crate__ikarita_reader_ruby__request__steps__classes
  crate__ikarita_reader_ruby__request__steps__follow__calls -.-> crate__ikarita_reader_ruby__request__steps__names
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
