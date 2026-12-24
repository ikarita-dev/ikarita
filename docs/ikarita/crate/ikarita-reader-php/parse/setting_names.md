---
type: Part
title: "module ikarita-reader-php::parse::setting_names"
description: "Finds the names of the settings that a PHP file reads, with Config, Configure or config(), and never their values."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::setting_names`

# module `ikarita-reader-php::parse::setting_names`

- Kind: module
- Code: [`crates/reader-php/src/parse/setting_names.rs`](../../../../../crates/reader-php/src/parse/setting_names.rs)

## What it does

> Finds the names of the settings that a PHP file reads, with Config, Configure or config(), and never their values.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit f5d29a1.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-php::parse::members`](members.md) · approximate · path in the code · [`crates/reader-php/src/parse/members.rs:104`](../../../../../crates/reader-php/src/parse/members.rs#L104)
- [module `ikarita-reader-php::parse::walk`](walk.md) · approximate · path in the code · [`crates/reader-php/src/parse/walk.rs:180`](../../../../../crates/reader-php/src/parse/walk.rs#L180)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__members["module members"]
  crate__ikarita_reader_php__parse__setting_Unames["module setting_names"]:::this
  crate__ikarita_reader_php__parse__walk["module walk"]
  crate__ikarita_reader_php__parse__members -.-> crate__ikarita_reader_php__parse__setting_Unames
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__setting_Unames
  classDef this stroke-width:3px
```
