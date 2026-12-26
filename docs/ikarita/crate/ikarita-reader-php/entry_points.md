---
type: Part
title: "module ikarita-reader-php::entry_points"
description: "Puts the routes of a PHP app on the files that answer them, at the line of the method, with the page that each route shows."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::entry_points`

# module `ikarita-reader-php::entry_points`

- Kind: module
- Code: [`crates/reader-php/src/entry_points.rs`](../../../../crates/reader-php/src/entry_points.rs)

## What it does

> Puts the routes of a PHP app on the files that answer them, at the line of the method, with the page that each route shows.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit a90815d. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-php/src/entry_points.rs:4`](../../../../crates/reader-php/src/entry_points.rs#L4)
- [module `ikarita-reader-php::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entry_points.rs:8`](../../../../crates/reader-php/src/entry_points.rs#L8)
- [module `ikarita-reader-php::cake`](cake.md) · approximate · `use` line · [`crates/reader-php/src/entry_points.rs:9`](../../../../crates/reader-php/src/entry_points.rs#L9)
- [module `ikarita-reader-php::child`](child.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/entry_points.rs:10`](../../../../crates/reader-php/src/entry_points.rs#L10)
- [module `ikarita-reader-php::classes`](classes.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entry_points.rs:11`](../../../../crates/reader-php/src/entry_points.rs#L11)
- [module `ikarita-reader-php::commands`](commands.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entry_points.rs:12`](../../../../crates/reader-php/src/entry_points.rs#L12)
- [module `ikarita-reader-php::entries`](entries.md) · approximate · `use` line · [`crates/reader-php/src/entry_points.rs:13`](../../../../crates/reader-php/src/entry_points.rs#L13)
- [module `ikarita-reader-php::jobs`](jobs.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entry_points.rs:14`](../../../../crates/reader-php/src/entry_points.rs#L14)
- [module `ikarita-reader-php::kinds`](kinds.md) · approximate · `use` line · [`crates/reader-php/src/entry_points.rs:15`](../../../../crates/reader-php/src/entry_points.rs#L15)
- [module `ikarita-reader-php::parse`](parse.md) · approximate · `use` line · [`crates/reader-php/src/entry_points.rs:16`](../../../../crates/reader-php/src/entry_points.rs#L16)
- [module `ikarita-reader-php::parts`](parts.md) · approximate · `use` line · [`crates/reader-php/src/entry_points.rs:17`](../../../../crates/reader-php/src/entry_points.rs#L17)
- [module `ikarita-reader-php::request`](request.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entry_points.rs:19`](../../../../crates/reader-php/src/entry_points.rs#L19)
- [module `ikarita-reader-php::routes`](routes.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-php/src/entry_points.rs:21`](../../../../crates/reader-php/src/entry_points.rs#L21)
- [module `ikarita-reader-php::run`](run.md) · approximate · `use` line · [`crates/reader-php/src/entry_points.rs:22`](../../../../crates/reader-php/src/entry_points.rs#L22)
- [module `ikarita-reader-php::views`](views.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-php/src/entry_points.rs:23`](../../../../crates/reader-php/src/entry_points.rs#L23)

Indirect: 13 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/facts.rs:14`](../../../../crates/reader-php/src/facts.rs#L14)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__child["module child"]:::outside
  crate__ikarita_reader_php__views["module views"]:::outside
  subgraph crate__ikarita_reader_php__entry_Upoints ["module entry_points"]
    crate__ikarita_reader_php__entry_Upoints__places["module places"]
  end
  crate__ikarita_reader_php__entry_Upoints__places -.-> crate__ikarita_model
  crate__ikarita_reader_php__entry_Upoints__places -.-> crate__ikarita_reader_php__child
  crate__ikarita_reader_php__entry_Upoints__places -.-> crate__ikarita_reader_php__views
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::entry_points::places`](entry_points/places.md) · The place of the method that answers a route, and the page that it shows (31e, 33a). · uses 3, used by 0
