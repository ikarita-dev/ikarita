---
type: Part
title: "module ikarita-reader-php::parse::walk"
description: "Walks the syntax tree of a PHP file and collects the names, calls, require lines and comments that become lines and descriptions on the map."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::walk`

# module `ikarita-reader-php::parse::walk`

- Kind: module
- Code: [`crates/reader-php/src/parse/walk.rs`](../../../../../crates/reader-php/src/parse/walk.rs)

## What it does

> Walks the syntax tree of a PHP file and collects the names, calls, require lines and comments that become lines and descriptions on the map.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit f30c41b. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse::address`](address.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk.rs:6`](../../../../../crates/reader-php/src/parse/walk.rs#L6)
- [module `ikarita-reader-php::parse::annotation`](annotation.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/parse/walk/classes.rs:3`](../../../../../crates/reader-php/src/parse/walk/classes.rs#L3)
- [module `ikarita-reader-php::parse::asks`](asks.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/walk.rs:16`](../../../../../crates/reader-php/src/parse/walk.rs#L16)
- [module `ikarita-reader-php::parse::collect`](collect.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk.rs:7`](../../../../../crates/reader-php/src/parse/walk.rs#L7)
- [module `ikarita-reader-php::parse::convention`](convention.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk.rs:8`](../../../../../crates/reader-php/src/parse/walk.rs#L8)
- [module `ikarita-reader-php::parse::doc`](doc.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-php/src/parse/walk.rs:16`](../../../../../crates/reader-php/src/parse/walk.rs#L16)
- [module `ikarita-reader-php::parse::env`](env.md) · approximate · path in the code · [`crates/reader-php/src/parse/walk.rs:100`](../../../../../crates/reader-php/src/parse/walk.rs#L100)
- [module `ikarita-reader-php::parse::errors`](errors.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk.rs:9`](../../../../../crates/reader-php/src/parse/walk.rs#L9)
- [module `ikarita-reader-php::parse::eval`](eval.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk.rs:10`](../../../../../crates/reader-php/src/parse/walk.rs#L10)
- [module `ikarita-reader-php::parse::members`](members.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk.rs:11`](../../../../../crates/reader-php/src/parse/walk.rs#L11)
- [module `ikarita-reader-php::parse::names`](names.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-php/src/parse/walk.rs:12`](../../../../../crates/reader-php/src/parse/walk.rs#L12)
- [module `ikarita-reader-php::parse::path`](path.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/walk.rs:13`](../../../../../crates/reader-php/src/parse/walk.rs#L13)
- [module `ikarita-reader-php::parse::reads`](reads.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk.rs:14`](../../../../../crates/reader-php/src/parse/walk.rs#L14)
- [module `ikarita-reader-php::parse::setting_names`](setting_names.md) · approximate · path in the code · [`crates/reader-php/src/parse/walk.rs:180`](../../../../../crates/reader-php/src/parse/walk.rs#L180)
- [module `ikarita-reader-php::parse::settings`](settings.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk.rs:15`](../../../../../crates/reader-php/src/parse/walk.rs#L15)

Indirect: 5 more parts, through the parts above.

## Used by

None.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 3 parts inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__annotation["module annotation"]:::outside
  crate__ikarita_reader_php__parse__doc["module doc"]:::outside
  crate__ikarita_reader_php__parse__names["module names"]:::outside
  subgraph crate__ikarita_reader_php__parse__walk ["module walk"]
    crate__ikarita_reader_php__parse__walk__blocks["module blocks"]
    crate__ikarita_reader_php__parse__walk__classes["module classes"]
    crate__ikarita_reader_php__parse__walk__imports["module imports"]
  end
  crate__ikarita_reader_php__parse__walk__blocks -.-> crate__ikarita_reader_php__parse__doc
  crate__ikarita_reader_php__parse__walk__classes -.-> crate__ikarita_reader_php__parse__annotation
  crate__ikarita_reader_php__parse__walk__imports -.-> crate__ikarita_reader_php__parse__names
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::parse::walk::blocks`](walk/blocks.md) · Finds the PHPDoc block that belongs to a class, or to a file with no class. · uses 1, used by 0
- [module `ikarita-reader-php::parse::walk::classes`](walk/classes.md) · Takes the declaration of a PHP class, interface, trait or enum with the classes that it extends. · uses 1, used by 0
- [module `ikarita-reader-php::parse::walk::imports`](walk/imports.md) · Reads the use lines of a PHP file, also the grouped ones, into the import tables. · uses 1, used by 0
