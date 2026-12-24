---
type: Part
title: "module ikarita-reader-php::classes"
description: "Finds the kept file of a PHP class for the routes, the views, the commands and the jobs of an app."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::classes`

# module `ikarita-reader-php::classes`

- Kind: module
- Code: [`crates/reader-php/src/classes.rs`](../../../../crates/reader-php/src/classes.rs)

## What it does

> Finds the kept file of a PHP class for the routes, the views, the commands and the jobs of an app.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 41f3510. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::child`](child.md) · approximate · `use` line · [`crates/reader-php/src/classes.rs:3`](../../../../crates/reader-php/src/classes.rs#L3)
- [module `ikarita-reader-php::index`](~69ndex.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/classes.rs:4`](../../../../crates/reader-php/src/classes.rs#L4)
- [module `ikarita-reader-php::lines`](lines.md) · approximate · `use` line · [`crates/reader-php/src/classes.rs:5`](../../../../crates/reader-php/src/classes.rs#L5)
- [module `ikarita-reader-php::parse`](parse.md) · approximate · `use` line · [`crates/reader-php/src/classes.rs:6`](../../../../crates/reader-php/src/classes.rs#L6)
- [module `ikarita-reader-php::run`](run.md) · approximate · `use` line · [`crates/reader-php/src/classes.rs:7`](../../../../crates/reader-php/src/classes.rs#L7)

Indirect: 19 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::entry_points`](entry_points.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entry_points.rs:11`](../../../../crates/reader-php/src/entry_points.rs#L11)
- [module `ikarita-reader-php::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/facts.rs:10`](../../../../crates/reader-php/src/facts.rs#L10)
- [module `ikarita-reader-php::jobs`](jobs.md) · approximate · `use` line · [`crates/reader-php/src/jobs.rs:8`](../../../../crates/reader-php/src/jobs.rs#L8)
- [module `ikarita-reader-php::request`](request.md) · approximate · 3 relations of parts inside · [`crates/reader-php/src/request/layouts.rs:9`](../../../../crates/reader-php/src/request/layouts.rs#L9)

Indirect: 22 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__child["module child"]
  crate__ikarita_reader_php__classes["module classes"]:::this
  crate__ikarita_reader_php__entry_Upoints["module entry_points"]
  crate__ikarita_reader_php__facts["module facts"]
  crate__ikarita_reader_php___T69ndex["module index"]
  crate__ikarita_reader_php__jobs["module jobs"]
  crate__ikarita_reader_php__lines["module lines"]
  crate__ikarita_reader_php__parse["module parse"]
  crate__ikarita_reader_php__request["module request"]
  crate__ikarita_reader_php__run["module run"]
  crate__ikarita_reader_php__classes -.-> crate__ikarita_reader_php__child
  crate__ikarita_reader_php__classes -.-> crate__ikarita_reader_php___T69ndex
  crate__ikarita_reader_php__classes -.-> crate__ikarita_reader_php__lines
  crate__ikarita_reader_php__classes -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__classes -.-> crate__ikarita_reader_php__run
  crate__ikarita_reader_php__entry_Upoints -.-> crate__ikarita_reader_php__classes
  crate__ikarita_reader_php__facts -.-> crate__ikarita_reader_php__classes
  crate__ikarita_reader_php__jobs -.-> crate__ikarita_reader_php__classes
  crate__ikarita_reader_php__request -.-> crate__ikarita_reader_php__classes
  classDef this stroke-width:3px
```
