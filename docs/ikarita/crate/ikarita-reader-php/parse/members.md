---
type: Part
title: "module ikarita-reader-php::parse::members"
description: "Takes from a PHP class its methods, its attributes, the views that it names and the texts that name a command."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::members`

# module `ikarita-reader-php::parse::members`

- Kind: module
- Code: [`crates/reader-php/src/parse/members.rs`](../../../../../crates/reader-php/src/parse/members.rs)

## What it does

> Takes from a PHP class its methods, its attributes, the views that it names and the texts that name a command.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 41f3510. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse::eval`](eval.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/members.rs:4`](../../../../../crates/reader-php/src/parse/members.rs#L4)
- [module `ikarita-reader-php::parse::inside`](inside.md) · approximate · path in the code · [`crates/reader-php/src/parse/members.rs:105`](../../../../../crates/reader-php/src/parse/members.rs#L105)
- [module `ikarita-reader-php::parse::names`](names.md) · approximate · `use` line · [`crates/reader-php/src/parse/members.rs:5`](../../../../../crates/reader-php/src/parse/members.rs#L5)
- [module `ikarita-reader-php::parse::setting_names`](setting_names.md) · approximate · path in the code · [`crates/reader-php/src/parse/members.rs:104`](../../../../../crates/reader-php/src/parse/members.rs#L104)
- [module `ikarita-reader-php::parse::value`](value.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/members.rs:6`](../../../../../crates/reader-php/src/parse/members.rs#L6)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::parse::annotation`](annotation.md) · approximate · `use` line · [`crates/reader-php/src/parse/annotation.rs:1`](../../../../../crates/reader-php/src/parse/annotation.rs#L1)
- [module `ikarita-reader-php::parse::asks`](asks.md) · approximate · `use` line · [`crates/reader-php/src/parse/asks.rs:10`](../../../../../crates/reader-php/src/parse/asks.rs#L10)
- [module `ikarita-reader-php::parse::calls`](calls.md) · approximate · `use` line · [`crates/reader-php/src/parse/calls.rs:8`](../../../../../crates/reader-php/src/parse/calls.rs#L8)
- [module `ikarita-reader-php::parse::inside`](inside.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/parse/inside.rs:10`](../../../../../crates/reader-php/src/parse/inside.rs#L10)
- [module `ikarita-reader-php::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk.rs:11`](../../../../../crates/reader-php/src/parse/walk.rs#L11)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__annotation["module annotation"]
  crate__ikarita_reader_php__parse__asks["module asks"]
  crate__ikarita_reader_php__parse__calls["module calls"]
  crate__ikarita_reader_php__parse__eval["module eval"]
  crate__ikarita_reader_php__parse__inside["module inside"]
  crate__ikarita_reader_php__parse__members["module members"]:::this
  crate__ikarita_reader_php__parse__names["module names"]
  crate__ikarita_reader_php__parse__setting_Unames["module setting_names"]
  crate__ikarita_reader_php__parse__value["module value"]
  crate__ikarita_reader_php__parse__walk["module walk"]
  crate__ikarita_reader_php__parse__annotation -.-> crate__ikarita_reader_php__parse__members
  crate__ikarita_reader_php__parse__asks -.-> crate__ikarita_reader_php__parse__members
  crate__ikarita_reader_php__parse__calls -.-> crate__ikarita_reader_php__parse__members
  crate__ikarita_reader_php__parse__inside -.-> crate__ikarita_reader_php__parse__members
  crate__ikarita_reader_php__parse__members -.-> crate__ikarita_reader_php__parse__eval
  crate__ikarita_reader_php__parse__members -.-> crate__ikarita_reader_php__parse__inside
  crate__ikarita_reader_php__parse__members -.-> crate__ikarita_reader_php__parse__names
  crate__ikarita_reader_php__parse__members -.-> crate__ikarita_reader_php__parse__setting_Unames
  crate__ikarita_reader_php__parse__members -.-> crate__ikarita_reader_php__parse__value
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__members
  classDef this stroke-width:3px
```
