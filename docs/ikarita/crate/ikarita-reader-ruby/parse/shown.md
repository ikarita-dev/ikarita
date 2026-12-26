---
type: Part
title: "module ikarita-reader-ruby::parse::shown"
description: "The templates that a file of code names (33f): `render`, the partials of a stream, the layout of a class and the template of an e-mail."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::parse`](../parse.md) › module `ikarita-reader-ruby::parse::shown`

# module `ikarita-reader-ruby::parse::shown`

- Kind: module
- Code: [`crates/reader-ruby/src/parse/shown.rs`](../../../../../crates/reader-ruby/src/parse/shown.rs)

## What it does

> The templates that a file of code names (33f): `render`, the partials of
> a stream, the layout of a class and the template of an e-mail. A name
> that is not a fixed text gives nothing.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-ruby::parse::redirects`](redirects.md) · approximate · `use` line · [`crates/reader-ruby/src/parse/redirects.rs:7`](../../../../../crates/reader-ruby/src/parse/redirects.rs#L7)
- [module `ikarita-reader-ruby::parse::walk`](walk.md) · approximate · path in the code · [`crates/reader-ruby/src/parse/walk.rs:248`](../../../../../crates/reader-ruby/src/parse/walk.rs#L248)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__parse__redirects["module redirects"]
  crate__ikarita_reader_ruby__parse__shown["module shown"]:::this
  crate__ikarita_reader_ruby__parse__walk["module walk"]
  crate__ikarita_reader_ruby__parse__redirects -.-> crate__ikarita_reader_ruby__parse__shown
  crate__ikarita_reader_ruby__parse__walk -.-> crate__ikarita_reader_ruby__parse__shown
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_reader_ruby__parse__shown ["module shown"]
    crate__ikarita_reader_ruby__parse__shown__layout["module layout"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-ruby::parse::shown::layout`](shown/layout.md) · The layout that the code of a controller asks for (33h): `layout false, only: :index` in the class, and `render layout: false` in an action. · uses 0, used by 0
