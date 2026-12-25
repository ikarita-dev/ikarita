---
type: Part
title: "module ikarita-reader-ruby::request::steps::callbacks"
description: "The callbacks of the controllers (33h): the methods that run around each action, with `only:`, `except:` and the skips, and the handlers of errors."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-ruby`](../../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::request`](../../request.md) › [module `ikarita-reader-ruby::request::steps`](../steps.md) › module `ikarita-reader-ruby::request::steps::callbacks`

# module `ikarita-reader-ruby::request::steps::callbacks`

- Kind: module
- Code: [`crates/reader-ruby/src/request/steps/callbacks.rs`](../../../../../../crates/reader-ruby/src/request/steps/callbacks.rs)

## What it does

> The callbacks of the controllers (33h): the methods that run around each
> action, with `only:`, `except:` and the skips, and the handlers of errors.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps/callbacks.rs:6`](../../../../../../crates/reader-ruby/src/request/steps/callbacks.rs#L6)
- [module `ikarita-reader-ruby::parse`](../../parse.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/callbacks.rs:12`](../../../../../../crates/reader-ruby/src/request/steps/callbacks.rs#L12)
- [module `ikarita-reader-ruby::request::steps::classes`](classes.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/callbacks.rs:10`](../../../../../../crates/reader-ruby/src/request/steps/callbacks.rs#L10)
- [module `ikarita-reader-ruby::request::steps::follow`](follow.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/callbacks.rs:11`](../../../../../../crates/reader-ruby/src/request/steps/callbacks.rs#L11)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::request::steps::follow`](follow.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/request/steps/follow/held.rs:6`](../../../../../../crates/reader-ruby/src/request/steps/follow/held.rs#L6)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  crate__ikarita_reader_ruby__request__steps__callbacks["module callbacks"]:::this
  crate__ikarita_reader_ruby__request__steps__classes["module classes"]
  crate__ikarita_reader_ruby__request__steps__follow["module follow"]
  crate__ikarita_reader_ruby__request__steps__callbacks -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__request__steps__callbacks -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__request__steps__callbacks -.-> crate__ikarita_reader_ruby__request__steps__classes
  crate__ikarita_reader_ruby__request__steps__callbacks -.-> crate__ikarita_reader_ruby__request__steps__follow
  crate__ikarita_reader_ruby__request__steps__follow -.-> crate__ikarita_reader_ruby__request__steps__callbacks
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
