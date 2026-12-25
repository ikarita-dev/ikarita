---
type: Part
title: "module ikarita-reader-ruby::request::steps::overridden"
description: "The methods that a class has too when a class above or a module has them (33h): one counts for each use of the class only when some code calls it with no word on which class it is."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-ruby`](../../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::request`](../../request.md) › [module `ikarita-reader-ruby::request::steps`](../steps.md) › module `ikarita-reader-ruby::request::steps::overridden`

# module `ikarita-reader-ruby::request::steps::overridden`

- Kind: module
- Code: [`crates/reader-ruby/src/request/steps/overridden.rs`](../../../../../../crates/reader-ruby/src/request/steps/overridden.rs)

## What it does

> The methods that a class has too when a class above or a module has them
> (33h): one counts for each use of the class only when some code calls it
> with no word on which class it is.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-ruby::parse`](../../parse.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps/overridden.rs:8`](../../../../../../crates/reader-ruby/src/request/steps/overridden.rs#L8)
- [module `ikarita-reader-ruby::request::steps::classes`](classes.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/overridden.rs:7`](../../../../../../crates/reader-ruby/src/request/steps/overridden.rs#L7)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::request::steps::follow`](follow.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps/follow.rs:11`](../../../../../../crates/reader-ruby/src/request/steps/follow.rs#L11)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  crate__ikarita_reader_ruby__request__steps__classes["module classes"]
  crate__ikarita_reader_ruby__request__steps__follow["module follow"]
  crate__ikarita_reader_ruby__request__steps__overridden["module overridden"]:::this
  crate__ikarita_reader_ruby__request__steps__follow -.-> crate__ikarita_reader_ruby__request__steps__overridden
  crate__ikarita_reader_ruby__request__steps__overridden -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__request__steps__overridden -.-> crate__ikarita_reader_ruby__request__steps__classes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
