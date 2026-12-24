---
type: Part
title: "module ikarita-reader-php::jobs"
description: "Makes the jobs of a PHP app from the schedules that its code declares, with the file or the app that each one runs."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::jobs`

# module `ikarita-reader-php::jobs`

- Kind: module
- Code: [`crates/reader-php/src/jobs.rs`](../../../../crates/reader-php/src/jobs.rs)

## What it does

> Makes the jobs of a PHP app from the schedules that its code declares, with the file or the app that each one runs.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 41f3510. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-php/src/jobs.rs:4`](../../../../crates/reader-php/src/jobs.rs#L4)
- [module `ikarita-reader-php::classes`](classes.md) · approximate · `use` line · [`crates/reader-php/src/jobs.rs:8`](../../../../crates/reader-php/src/jobs.rs#L8)
- [module `ikarita-reader-php::entries`](entries.md) · approximate · `use` line · [`crates/reader-php/src/jobs.rs:9`](../../../../crates/reader-php/src/jobs.rs#L9)
- [module `ikarita-reader-php::kinds`](kinds.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/jobs.rs:10`](../../../../crates/reader-php/src/jobs.rs#L10)
- [module `ikarita-reader-php::parse`](parse.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/jobs.rs:11`](../../../../crates/reader-php/src/jobs.rs#L11)
- [module `ikarita-reader-php::parts`](parts.md) · approximate · `use` line · [`crates/reader-php/src/jobs.rs:12`](../../../../crates/reader-php/src/jobs.rs#L12)
- [module `ikarita-reader-php::request`](request.md) · approximate · `use` line · [`crates/reader-php/src/jobs.rs:13`](../../../../crates/reader-php/src/jobs.rs#L13)
- [module `ikarita-reader-php::run`](run.md) · approximate · `use` line · [`crates/reader-php/src/jobs.rs:14`](../../../../crates/reader-php/src/jobs.rs#L14)

Indirect: 16 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::entry_points`](entry_points.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entry_points.rs:14`](../../../../crates/reader-php/src/entry_points.rs#L14)
- [module `ikarita-reader-php::parse`](parse.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/parse/eval/chain.rs:6`](../../../../crates/reader-php/src/parse/eval/chain.rs#L6)
- [module `ikarita-reader-php::routes`](routes.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/routes.rs:4`](../../../../crates/reader-php/src/routes.rs#L4)

Indirect: 23 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 4 related parts outside and 5 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__kinds["module kinds"]:::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__routes["module routes"]:::outside
  subgraph crate__ikarita_reader_php__jobs ["module jobs"]
    crate__ikarita_reader_php__jobs__laravel["module laravel"]
  end
  crate__ikarita_reader_php__jobs__laravel -.-> crate__ikarita_model
  crate__ikarita_reader_php__jobs__laravel -.-> crate__ikarita_reader_php__kinds
  crate__ikarita_reader_php__jobs__laravel -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__parse -.-> crate__ikarita_reader_php__jobs__laravel
  crate__ikarita_reader_php__routes -.-> crate__ikarita_reader_php__jobs__laravel
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::jobs::laravel`](jobs/laravel.md) · Reads one schedule of Laravel: what it runs, its time as the code writes it, and its environments. · uses 3, used by 2
