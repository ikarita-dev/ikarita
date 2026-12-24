---
type: Part
title: "module ikarita-reader-php::parse::inside"
description: "Reads what each method of a PHP class names: other methods, classes, tables, templates and settings."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::inside`

# module `ikarita-reader-php::parse::inside`

- Kind: module
- Code: [`crates/reader-php/src/parse/inside.rs`](../../../../../crates/reader-php/src/parse/inside.rs)

## What it does

The description file:

> Reads what each method of a PHP class names: other methods, classes, tables, templates and settings. The path of a request needs it to go from one method to the next one.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 31f88ba.

The doc comment:

> What each method of a file names, so that the map can follow one route to the code, the tables and the pages that its method uses (33b, "Release C").

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse::calls`](calls.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/inside.rs:8`](../../../../../crates/reader-php/src/parse/inside.rs#L8)
- [module `ikarita-reader-php::parse::members`](members.md) · approximate · `use` line · [`crates/reader-php/src/parse/inside.rs:9`](../../../../../crates/reader-php/src/parse/inside.rs#L9)
- [module `ikarita-reader-php::parse::value`](value.md) · approximate · `use` line · [`crates/reader-php/src/parse/inside.rs:10`](../../../../../crates/reader-php/src/parse/inside.rs#L10)

Indirect: 6 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::parse::calls`](calls.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/calls.rs:7`](../../../../../crates/reader-php/src/parse/calls.rs#L7)
- [module `ikarita-reader-php::parse::members`](members.md) · approximate · path in the code · [`crates/reader-php/src/parse/members.rs:105`](../../../../../crates/reader-php/src/parse/members.rs#L105)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__calls["module calls"]
  crate__ikarita_reader_php__parse__inside["module inside"]:::this
  crate__ikarita_reader_php__parse__members["module members"]
  crate__ikarita_reader_php__parse__value["module value"]
  crate__ikarita_reader_php__parse__calls -.-> crate__ikarita_reader_php__parse__inside
  crate__ikarita_reader_php__parse__inside -.-> crate__ikarita_reader_php__parse__calls
  crate__ikarita_reader_php__parse__inside -.-> crate__ikarita_reader_php__parse__members
  crate__ikarita_reader_php__parse__inside -.-> crate__ikarita_reader_php__parse__value
  crate__ikarita_reader_php__parse__members -.-> crate__ikarita_reader_php__parse__inside
  classDef this stroke-width:3px
```
