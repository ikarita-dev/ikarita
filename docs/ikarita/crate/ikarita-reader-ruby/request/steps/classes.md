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

- [module `ikarita-reader-ruby::index`](../../~69ndex.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-ruby/src/request/steps/classes.rs:8`](../../../../../../crates/reader-ruby/src/request/steps/classes.rs#L8)
- [module `ikarita-reader-ruby::parse`](../../parse.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-ruby/src/request/steps/classes.rs:9`](../../../../../../crates/reader-ruby/src/request/steps/classes.rs#L9)
- [module `ikarita-reader-ruby::paths`](../../paths.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/classes.rs:10`](../../../../../../crates/reader-ruby/src/request/steps/classes.rs#L10)

## Used by

- [module `ikarita-reader-ruby::request::steps::callbacks`](callbacks.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/callbacks.rs:10`](../../../../../../crates/reader-ruby/src/request/steps/callbacks.rs#L10)
- [module `ikarita-reader-ruby::request::steps::follow`](follow.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-ruby/src/request/steps/follow.rs:10`](../../../../../../crates/reader-ruby/src/request/steps/follow.rs#L10)
- [module `ikarita-reader-ruby::request::steps::overridden`](overridden.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/overridden.rs:7`](../../../../../../crates/reader-ruby/src/request/steps/overridden.rs#L7)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby___T69ndex["module index"]:::outside
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  crate__ikarita_reader_ruby__paths["module paths"]:::outside
  crate__ikarita_reader_ruby__request__steps__callbacks["module callbacks"]
  crate__ikarita_reader_ruby__request__steps__classes["module classes"]:::this
  crate__ikarita_reader_ruby__request__steps__follow["module follow"]
  crate__ikarita_reader_ruby__request__steps__overridden["module overridden"]
  crate__ikarita_reader_ruby__request__steps__callbacks -.-> crate__ikarita_reader_ruby__request__steps__classes
  crate__ikarita_reader_ruby__request__steps__classes -.-> crate__ikarita_reader_ruby___T69ndex
  crate__ikarita_reader_ruby__request__steps__classes -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__request__steps__classes -.-> crate__ikarita_reader_ruby__paths
  crate__ikarita_reader_ruby__request__steps__follow -.-> crate__ikarita_reader_ruby__request__steps__classes
  crate__ikarita_reader_ruby__request__steps__overridden -.-> crate__ikarita_reader_ruby__request__steps__classes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_ruby___T69ndex["module index"]:::outside
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  subgraph crate__ikarita_reader_ruby__request__steps__classes ["module classes"]
    crate__ikarita_reader_ruby__request__steps__classes__opens["module opens"]
    crate__ikarita_reader_ruby__request__steps__classes__said["module said"]
  end
  crate__ikarita_reader_ruby__request__steps__classes__opens -.-> crate__ikarita_reader_ruby___T69ndex
  crate__ikarita_reader_ruby__request__steps__classes__opens -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__request__steps__classes__said -.-> crate__ikarita_reader_ruby__parse
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-ruby::request::steps::classes::opens`](classes/opens.md) · The modules that a file opens only to put another one in them (33h). · uses 2, used by 0
- [module `ikarita-reader-ruby::request::steps::classes::said`](classes/said.md) · What a class says for each name (33h): its methods, its attributes and the methods that another object does. · uses 1, used by 0
