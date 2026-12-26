---
type: Part
title: "module ikarita-reader-ruby::request::steps::follow::by_rule"
description: "The calls that name a file by a rule of Rails or of a gem (33h): `render @repairs` and `authorize @repair`."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-ruby`](../../../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::request`](../../../request.md) › [module `ikarita-reader-ruby::request::steps`](../../steps.md) › [module `ikarita-reader-ruby::request::steps::follow`](../follow.md) › module `ikarita-reader-ruby::request::steps::follow::by_rule`

# module `ikarita-reader-ruby::request::steps::follow::by_rule`

- Kind: module
- Code: [`crates/reader-ruby/src/request/steps/follow/by_rule.rs`](../../../../../../../crates/reader-ruby/src/request/steps/follow/by_rule.rs)

## What it does

> The calls that name a file by a rule of Rails or of a gem (33h):
> `render @repairs` and `authorize @repair`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps/follow/by_rule.rs:4`](../../../../../../../crates/reader-ruby/src/request/steps/follow/by_rule.rs#L4)
- [module `ikarita-reader-ruby::index`](../../../~69ndex.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/follow/by_rule.rs:8`](../../../../../../../crates/reader-ruby/src/request/steps/follow/by_rule.rs#L8)
- [module `ikarita-reader-ruby::parse`](../../../parse.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/follow/by_rule.rs:9`](../../../../../../../crates/reader-ruby/src/request/steps/follow/by_rule.rs#L9)
- [module `ikarita-reader-ruby::request::steps::classes`](../classes.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps/follow/by_rule.rs:6`](../../../../../../../crates/reader-ruby/src/request/steps/follow/by_rule.rs#L6)
- [module `ikarita-reader-ruby::request::views`](../../views.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/follow/by_rule.rs:10`](../../../../../../../crates/reader-ruby/src/request/steps/follow/by_rule.rs#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby___T69ndex["module index"]:::outside
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  crate__ikarita_reader_ruby__request__steps__classes["module classes"]:::outside
  crate__ikarita_reader_ruby__request__steps__follow__by_Urule["module by_rule"]:::this
  crate__ikarita_reader_ruby__request__views["module views"]:::outside
  crate__ikarita_reader_ruby__request__steps__follow__by_Urule -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__request__steps__follow__by_Urule -.-> crate__ikarita_reader_ruby___T69ndex
  crate__ikarita_reader_ruby__request__steps__follow__by_Urule -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__request__steps__follow__by_Urule -.-> crate__ikarita_reader_ruby__request__steps__classes
  crate__ikarita_reader_ruby__request__steps__follow__by_Urule -.-> crate__ikarita_reader_ruby__request__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
