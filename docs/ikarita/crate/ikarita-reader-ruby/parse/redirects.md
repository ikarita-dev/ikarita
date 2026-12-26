---
type: Part
title: "module ikarita-reader-ruby::parse::redirects"
description: "Whether an action always answers with a redirect, a head, data or another view that it names (33h): Rails then never shows the view with its name."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::parse`](../parse.md) › module `ikarita-reader-ruby::parse::redirects`

# module `ikarita-reader-ruby::parse::redirects`

- Kind: module
- Code: [`crates/reader-ruby/src/parse/redirects.rs`](../../../../../crates/reader-ruby/src/parse/redirects.rs)

## What it does

> Whether an action always answers with a redirect, a head, data or another
> view that it names (33h): Rails then never shows the view with its name.
> One way without it is enough to keep the view.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-ruby::parse::shown`](shown.md) · approximate · `use` line · [`crates/reader-ruby/src/parse/redirects.rs:7`](../../../../../crates/reader-ruby/src/parse/redirects.rs#L7)

## Used by

- [module `ikarita-reader-ruby::parse::model`](model.md) · approximate · path in the code · [`crates/reader-ruby/src/parse/model.rs:108`](../../../../../crates/reader-ruby/src/parse/model.rs#L108)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__parse__model["module model"]
  crate__ikarita_reader_ruby__parse__redirects["module redirects"]:::this
  crate__ikarita_reader_ruby__parse__shown["module shown"]
  crate__ikarita_reader_ruby__parse__model -.-> crate__ikarita_reader_ruby__parse__redirects
  crate__ikarita_reader_ruby__parse__redirects -.-> crate__ikarita_reader_ruby__parse__shown
  classDef this stroke-width:3px
```
