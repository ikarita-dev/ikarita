---
type: Part
title: "module ikarita-reader-ruby::run"
description: "One run of the reader before its facts: the Apps, their words, the plan of each code file, the parse of the kept files and the files that a `require` brings back (27b)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::run`

# module `ikarita-reader-ruby::run`

- Kind: module
- Code: [`crates/reader-ruby/src/run.rs`](../../../../crates/reader-ruby/src/run.rs)

## What it does

> One run of the reader before its facts: the Apps, their words, the
> plan of each code file, the parse of the kept files and the files
> that a `require` brings back (27b). An App with no kept code file and
> no `config.ru` is no App (27a), and the run is made again without it;
> each file is parsed one time.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/run.rs:9`](../../../../crates/reader-ruby/src/run.rs#L9)
- [module `ikarita-reader-ruby::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/run.rs:11`](../../../../crates/reader-ruby/src/run.rs#L11)
- [module `ikarita-reader-ruby::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/run.rs:12`](../../../../crates/reader-ruby/src/run.rs#L12)
- [module `ikarita-reader-ruby::deps`](deps.md) · approximate · `use` line · [`crates/reader-ruby/src/run.rs:13`](../../../../crates/reader-ruby/src/run.rs#L13)
- [module `ikarita-reader-ruby::keep`](keep.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/run.rs:14`](../../../../crates/reader-ruby/src/run.rs#L14)
- [module `ikarita-reader-ruby::paths`](paths.md) · approximate · `use` line · [`crates/reader-ruby/src/run.rs:15`](../../../../crates/reader-ruby/src/run.rs#L15)
- [module `ikarita-reader-ruby::require`](require.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/run.rs:16`](../../../../crates/reader-ruby/src/run.rs#L16)
- [module `ikarita-reader-ruby::word`](word.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/run.rs:17`](../../../../crates/reader-ruby/src/run.rs#L17)

Indirect: 14 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::entries`](entries.md) · approximate · `use` line · [`crates/reader-ruby/src/entries.rs:10`](../../../../crates/reader-ruby/src/entries.rs#L10)
- [module `ikarita-reader-ruby::entry_points`](entry_points.md) · approximate · `use` line · [`crates/reader-ruby/src/entry_points.rs:23`](../../../../crates/reader-ruby/src/entry_points.rs#L23)
- [module `ikarita-reader-ruby::facts`](facts.md) · approximate · `use` line · [`crates/reader-ruby/src/facts.rs:24`](../../../../crates/reader-ruby/src/facts.rs#L24)
- [module `ikarita-reader-ruby::folders`](folders.md) · approximate · `use` line · [`crates/reader-ruby/src/folders.rs:14`](../../../../crates/reader-ruby/src/folders.rs#L14)
- [module `ikarita-reader-ruby::inflections`](inflections.md) · approximate · `use` line · [`crates/reader-ruby/src/inflections.rs:15`](../../../../crates/reader-ruby/src/inflections.rs#L15)
- [module `ikarita-reader-ruby::jobs`](jobs.md) · approximate · `use` line · [`crates/reader-ruby/src/jobs.rs:21`](../../../../crates/reader-ruby/src/jobs.rs#L21)
- [module `ikarita-reader-ruby::parts`](parts.md) · approximate · `use` line · [`crates/reader-ruby/src/parts.rs:17`](../../../../crates/reader-ruby/src/parts.rs#L17)
- [module `ikarita-reader-ruby::request`](request.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-ruby/src/request.rs:11`](../../../../crates/reader-ruby/src/request.rs#L11)
- [module `ikarita-reader-ruby::services`](services.md) · approximate · `use` line · [`crates/reader-ruby/src/services.rs:20`](../../../../crates/reader-ruby/src/services.rs#L20)
- [module `ikarita-reader-ruby::tables`](tables.md) · approximate · `use` line · [`crates/reader-ruby/src/tables.rs:15`](../../../../crates/reader-ruby/src/tables.rs#L15)

Indirect: 10 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
