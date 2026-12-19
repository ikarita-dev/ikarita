---
type: Part
title: "module ikarita-reader-ruby::parse::doc"
description: "The comments of a Ruby file that can be a description (27b, \"The description of a file\"; D405): the `#` block directly above a `class` or `module` line, and the first comment of the file."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::parse`](../parse.md) › module `ikarita-reader-ruby::parse::doc`

# module `ikarita-reader-ruby::parse::doc`

- Kind: module
- Code: [`crates/reader-ruby/src/parse/doc.rs`](../../../../../crates/reader-ruby/src/parse/doc.rs)

## What it does

> The comments of a Ruby file that can be a description (27b, "The
> description of a file"; D405): the `#` block directly above a `class`
> or `module` line, and the first comment of the file. A line for a
> tool (a magic comment, `#!`, RuboCop) never counts and ends a block;
> a divider is never a description; a YARD tag ends the text.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-ruby::parse::walk`](walk.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/parse/walk.rs:11`](../../../../../crates/reader-ruby/src/parse/walk.rs#L11)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__parse__doc["module doc"]:::this
  crate__ikarita_reader_ruby__parse__walk["module walk"]
  crate__ikarita_reader_ruby__parse__walk -.-> crate__ikarita_reader_ruby__parse__doc
  classDef this stroke-width:3px
```
