---
type: Part
title: "module ikarita-reader-ruby::request::steps::classes"
description: "The classes of a Rails app by their files (33h): the class above, the modules in it, and the file that has a method."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-ruby`](../../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::request`](../../request.md) › [module `ikarita-reader-ruby::request::steps`](../steps.md) › module `ikarita-reader-ruby::request::steps::classes`

# module `ikarita-reader-ruby::request::steps::classes`

- Kind: module
- Code: [`crates/reader-ruby/src/request/steps/classes.rs`](../../../../../../crates/reader-ruby/src/request/steps/classes.rs)

## What it does

> The classes of a Rails app by their files (33h): the class above, the
> modules in it, and the file that has a method.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-ruby::index`](../../~69ndex.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/classes.rs:8`](../../../../../../crates/reader-ruby/src/request/steps/classes.rs#L8)
- [module `ikarita-reader-ruby::parse`](../../parse.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/classes.rs:9`](../../../../../../crates/reader-ruby/src/request/steps/classes.rs#L9)
- [module `ikarita-reader-ruby::paths`](../../paths.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/classes.rs:10`](../../../../../../crates/reader-ruby/src/request/steps/classes.rs#L10)

## Used by

- [module `ikarita-reader-ruby::request::steps::follow`](follow.md) · approximate · `use` line, path in the code, and 4 relations of parts inside · [`crates/reader-ruby/src/request/steps/follow.rs:10`](../../../../../../crates/reader-ruby/src/request/steps/follow.rs#L10)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby___T69ndex["module index"]:::outside
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  crate__ikarita_reader_ruby__paths["module paths"]:::outside
  crate__ikarita_reader_ruby__request__steps__classes["module classes"]:::this
  crate__ikarita_reader_ruby__request__steps__follow["module follow"]
  crate__ikarita_reader_ruby__request__steps__classes -.-> crate__ikarita_reader_ruby___T69ndex
  crate__ikarita_reader_ruby__request__steps__classes -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__request__steps__classes -.-> crate__ikarita_reader_ruby__paths
  crate__ikarita_reader_ruby__request__steps__follow -.-> crate__ikarita_reader_ruby__request__steps__classes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
