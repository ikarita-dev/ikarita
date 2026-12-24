---
type: Part
title: "module ikarita-reader-php::child"
description: "Parses the PHP files in the parse child and refuses a file over a limit, so that one bad file never stops the map."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::child`

# module `ikarita-reader-php::child`

- Kind: module
- Code: [`crates/reader-php/src/child.rs`](../../../../crates/reader-php/src/child.rs)

## What it does

> Parses the PHP files in the parse child and refuses a file over a limit, so that one bad file never stops the map.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 92004a0. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-php/src/child.rs:4`](../../../../crates/reader-php/src/child.rs#L4)
- [module `ikarita-reader-php::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/child.rs:7`](../../../../crates/reader-php/src/child.rs#L7)
- [module `ikarita-reader-php::stack`](stack.md) · approximate · `use` line · [`crates/reader-php/src/child.rs:8`](../../../../crates/reader-php/src/child.rs#L8)

Indirect: 21 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::apps`](apps.md) · approximate · `use` line · [`crates/reader-php/src/apps.rs:5`](../../../../crates/reader-php/src/apps.rs#L5)
- [module `ikarita-reader-php::classes`](classes.md) · approximate · `use` line · [`crates/reader-php/src/classes.rs:3`](../../../../crates/reader-php/src/classes.rs#L3)
- [module `ikarita-reader-php::engine`](engine.md) · approximate · `use` line · [`crates/reader-php/src/engine.rs:4`](../../../../crates/reader-php/src/engine.rs#L4)
- [module `ikarita-reader-php::entries`](entries.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entries.rs:5`](../../../../crates/reader-php/src/entries.rs#L5)
- [module `ikarita-reader-php::entry_points`](entry_points.md) · approximate · `use` line · [`crates/reader-php/src/entry_points.rs:9`](../../../../crates/reader-php/src/entry_points.rs#L9)
- [module `ikarita-reader-php::facts`](facts.md) · approximate · `use` line · [`crates/reader-php/src/facts.rs:5`](../../../../crates/reader-php/src/facts.rs#L5)
- [module `ikarita-reader-php::keep`](keep.md) · approximate · `use` line · [`crates/reader-php/src/keep.rs:6`](../../../../crates/reader-php/src/keep.rs#L6)
- [module `ikarita-reader-php::lines`](lines.md) · approximate · `use` line · [`crates/reader-php/src/lines.rs:7`](../../../../crates/reader-php/src/lines.rs#L7)
- [module `ikarita-reader-php::parts`](parts.md) · approximate · `use` line · [`crates/reader-php/src/parts.rs:9`](../../../../crates/reader-php/src/parts.rs#L9)
- [module `ikarita-reader-php::routes`](routes.md) · approximate · 4 relations of parts inside · [`crates/reader-php/src/routes/cake.rs:6`](../../../../crates/reader-php/src/routes/cake.rs#L6)
- [module `ikarita-reader-php::run`](run.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/run.rs:6`](../../../../crates/reader-php/src/run.rs#L6)
- [module `ikarita-reader-php::services`](services.md) · approximate · `use` line · [`crates/reader-php/src/services.rs:10`](../../../../crates/reader-php/src/services.rs#L10)

Indirect: 13 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  subgraph crate__ikarita_reader_php__child ["module child"]
    crate__ikarita_reader_php__child__files["module files"]
  end
  crate__ikarita_reader_php__child__files -.-> crate__ikarita_model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::child::files`](child/files.md) · Asks the parse child for the facts of the PHP files, many files in each request, and keeps each answer. · uses 1, used by 0
