---
type: Part
title: "module ikarita-reader-php::keep"
description: "Decides which PHP files are on the map: the code that Composer loads, without tests, migrations, configuration and built files."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::keep`

# module `ikarita-reader-php::keep`

- Kind: module
- Code: [`crates/reader-php/src/keep.rs`](../../../../crates/reader-php/src/keep.rs)

## What it does

> Decides which PHP files are on the map: the code that Composer loads, without tests, migrations, configuration and built files.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit f1bf27a.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/keep.rs:3`](../../../../crates/reader-php/src/keep.rs#L3)
- [module `ikarita-reader-php::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/keep.rs:5`](../../../../crates/reader-php/src/keep.rs#L5)
- [module `ikarita-reader-php::child`](child.md) · approximate · `use` line · [`crates/reader-php/src/keep.rs:6`](../../../../crates/reader-php/src/keep.rs#L6)
- [module `ikarita-reader-php::paths`](paths.md) · approximate · `use` line · [`crates/reader-php/src/keep.rs:7`](../../../../crates/reader-php/src/keep.rs#L7)

Indirect: 20 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::apps`](apps.md) · approximate · `use` line · [`crates/reader-php/src/apps.rs:7`](../../../../crates/reader-php/src/apps.rs#L7)
- [module `ikarita-reader-php::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/facts.rs:10`](../../../../crates/reader-php/src/facts.rs#L10)
- [module `ikarita-reader-php::parts`](parts.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parts.rs:12`](../../../../crates/reader-php/src/parts.rs#L12)
- [module `ikarita-reader-php::reads`](reads.md) · approximate · `use` line · [`crates/reader-php/src/reads.rs:6`](../../../../crates/reader-php/src/reads.rs#L6)
- [module `ikarita-reader-php::run`](run.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/run.rs:7`](../../../../crates/reader-php/src/run.rs#L7)

Indirect: 20 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__apps["module apps"]
  crate__ikarita_reader_php__child["module child"]
  crate__ikarita_reader_php__facts["module facts"]
  crate__ikarita_reader_php__keep["module keep"]:::this
  crate__ikarita_reader_php__parts["module parts"]
  crate__ikarita_reader_php__paths["module paths"]
  crate__ikarita_reader_php__reads["module reads"]
  crate__ikarita_reader_php__run["module run"]
  crate__ikarita_reader_php__apps -.-> crate__ikarita_reader_php__keep
  crate__ikarita_reader_php__facts -.-> crate__ikarita_reader_php__keep
  crate__ikarita_reader_php__keep -.-> crate__ikarita_model
  crate__ikarita_reader_php__keep -.-> crate__ikarita_reader_php__apps
  crate__ikarita_reader_php__keep -.-> crate__ikarita_reader_php__child
  crate__ikarita_reader_php__keep -.-> crate__ikarita_reader_php__paths
  crate__ikarita_reader_php__parts -.-> crate__ikarita_reader_php__keep
  crate__ikarita_reader_php__reads -.-> crate__ikarita_reader_php__keep
  crate__ikarita_reader_php__run -.-> crate__ikarita_reader_php__keep
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
