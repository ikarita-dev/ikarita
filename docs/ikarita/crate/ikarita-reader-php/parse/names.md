---
type: Part
title: "module ikarita-reader-php::parse::names"
description: "Gives each class and function name of a PHP file its full name, by the namespace and the use lines, as PHP does."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::names`

# module `ikarita-reader-php::parse::names`

- Kind: module
- Code: [`crates/reader-php/src/parse/names.rs`](../../../../../crates/reader-php/src/parse/names.rs)

## What it does

> Gives each class and function name of a PHP file its full name, by the namespace and the use lines, as PHP does.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 92004a0. The code changed after this text.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-php::parse::annotation`](annotation.md) · approximate · `use` line · [`crates/reader-php/src/parse/annotation.rs:2`](../../../../../crates/reader-php/src/parse/annotation.rs#L2)
- [module `ikarita-reader-php::parse::eval`](eval.md) · approximate · `use` line · [`crates/reader-php/src/parse/eval.rs:5`](../../../../../crates/reader-php/src/parse/eval.rs#L5)
- [module `ikarita-reader-php::parse::members`](members.md) · approximate · `use` line · [`crates/reader-php/src/parse/members.rs:5`](../../../../../crates/reader-php/src/parse/members.rs#L5)
- [module `ikarita-reader-php::parse::script`](script.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/script.rs:6`](../../../../../crates/reader-php/src/parse/script.rs#L6)
- [module `ikarita-reader-php::parse::walk`](walk.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-php/src/parse/walk.rs:12`](../../../../../crates/reader-php/src/parse/walk.rs#L12)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__annotation["module annotation"]
  crate__ikarita_reader_php__parse__eval["module eval"]
  crate__ikarita_reader_php__parse__members["module members"]
  crate__ikarita_reader_php__parse__names["module names"]:::this
  crate__ikarita_reader_php__parse__script["module script"]
  crate__ikarita_reader_php__parse__walk["module walk"]
  crate__ikarita_reader_php__parse__annotation -.-> crate__ikarita_reader_php__parse__names
  crate__ikarita_reader_php__parse__eval -.-> crate__ikarita_reader_php__parse__names
  crate__ikarita_reader_php__parse__members -.-> crate__ikarita_reader_php__parse__names
  crate__ikarita_reader_php__parse__script -.-> crate__ikarita_reader_php__parse__names
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__names
  classDef this stroke-width:3px
```
