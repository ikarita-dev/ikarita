---
type: Part
title: "module ikarita-reader-php::entries"
description: "The texts of what the PHP reader did not look for, or could not read, with their places."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::entries`

# module `ikarita-reader-php::entries`

- Kind: module
- Code: [`crates/reader-php/src/entries.rs`](../../../../crates/reader-php/src/entries.rs)

## What it does

> The texts of what the PHP reader did not look for, or could not read, with their places.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit f30c41b. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entries.rs:3`](../../../../crates/reader-php/src/entries.rs#L3)
- [module `ikarita-reader-php::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entries.rs:5`](../../../../crates/reader-php/src/entries.rs#L5)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::entry_points`](entry_points.md) · approximate · `use` line · [`crates/reader-php/src/entry_points.rs:7`](../../../../crates/reader-php/src/entry_points.rs#L7)
- [module `ikarita-reader-php::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/facts.rs:6`](../../../../crates/reader-php/src/facts.rs#L6)
- [module `ikarita-reader-php::lines`](lines.md) · approximate · `use` line · [`crates/reader-php/src/lines.rs:8`](../../../../crates/reader-php/src/lines.rs#L8)
- [module `ikarita-reader-php::routes`](routes.md) · approximate · `use` line, and 5 relations of parts inside · [`crates/reader-php/src/routes.rs:3`](../../../../crates/reader-php/src/routes.rs#L3)
- [module `ikarita-reader-php::services`](services.md) · approximate · `use` line · [`crates/reader-php/src/services.rs:11`](../../../../crates/reader-php/src/services.rs#L11)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__child["module child"]
  crate__ikarita_reader_php__entries["module entries"]:::this
  crate__ikarita_reader_php__entry_Upoints["module entry_points"]
  crate__ikarita_reader_php__facts["module facts"]
  crate__ikarita_reader_php__lines["module lines"]
  crate__ikarita_reader_php__routes["module routes"]
  crate__ikarita_reader_php__services["module services"]
  crate__ikarita_reader_php__entries -.-> crate__ikarita_model
  crate__ikarita_reader_php__entries -.-> crate__ikarita_reader_php__child
  crate__ikarita_reader_php__entry_Upoints -.-> crate__ikarita_reader_php__entries
  crate__ikarita_reader_php__facts -.-> crate__ikarita_reader_php__entries
  crate__ikarita_reader_php__lines -.-> crate__ikarita_reader_php__entries
  crate__ikarita_reader_php__routes -.-> crate__ikarita_reader_php__entries
  crate__ikarita_reader_php__services -.-> crate__ikarita_reader_php__entries
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
