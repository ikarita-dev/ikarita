---
type: Part
title: "module ikarita-reader-ruby::request::steps::follow::events"
description: "What happens to a record (33h): the callbacks, the validators and the records that go away with it, by the event that runs them."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-ruby`](../../../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::request`](../../../request.md) › [module `ikarita-reader-ruby::request::steps`](../../steps.md) › [module `ikarita-reader-ruby::request::steps::follow`](../follow.md) › module `ikarita-reader-ruby::request::steps::follow::events`

# module `ikarita-reader-ruby::request::steps::follow::events`

- Kind: module
- Code: [`crates/reader-ruby/src/request/steps/follow/events.rs`](../../../../../../../crates/reader-ruby/src/request/steps/follow/events.rs)

## What it does

> What happens to a record (33h): the callbacks, the validators and the
> records that go away with it, by the event that runs them.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps/follow/events.rs:4`](../../../../../../../crates/reader-ruby/src/request/steps/follow/events.rs#L4)
- [module `ikarita-reader-ruby::parse`](../../../parse.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps/follow/events.rs:9`](../../../../../../../crates/reader-ruby/src/request/steps/follow/events.rs#L9)
- [module `ikarita-reader-ruby::request::steps::classes`](../classes.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps/follow/events.rs:6`](../../../../../../../crates/reader-ruby/src/request/steps/follow/events.rs#L6)
- [module `ikarita-reader-ruby::request::steps::names`](../names.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps/follow/events.rs:7`](../../../../../../../crates/reader-ruby/src/request/steps/follow/events.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  crate__ikarita_reader_ruby__request__steps__classes["module classes"]:::outside
  crate__ikarita_reader_ruby__request__steps__follow__events["module events"]:::this
  crate__ikarita_reader_ruby__request__steps__names["module names"]:::outside
  crate__ikarita_reader_ruby__request__steps__follow__events -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__request__steps__follow__events -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__request__steps__follow__events -.-> crate__ikarita_reader_ruby__request__steps__classes
  crate__ikarita_reader_ruby__request__steps__follow__events -.-> crate__ikarita_reader_ruby__request__steps__names
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
