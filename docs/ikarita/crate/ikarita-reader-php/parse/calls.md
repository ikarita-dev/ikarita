---
type: Part
title: "module ikarita-reader-php::parse::calls"
description: "Finds for each call in a PHP method the class of its object, so that a request goes on to one method and not to a complete class."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::calls`

# module `ikarita-reader-php::parse::calls`

- Kind: module
- Code: [`crates/reader-php/src/parse/calls.rs`](../../../../../crates/reader-php/src/parse/calls.rs)

## What it does

The description file:

> Finds for each call in a PHP method the class of its object, so that a request goes on to one method and not to a complete class.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 31f88ba.

The doc comment:

> The object of each call of a method, so that the path of a request goes to one method of the next class and not to all of them (33b, "Release C").

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse::inside`](inside.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/calls.rs:7`](../../../../../crates/reader-php/src/parse/calls.rs#L7)
- [module `ikarita-reader-php::parse::members`](members.md) · approximate · `use` line · [`crates/reader-php/src/parse/calls.rs:8`](../../../../../crates/reader-php/src/parse/calls.rs#L8)

Indirect: 8 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::parse::inside`](inside.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/inside.rs:9`](../../../../../crates/reader-php/src/parse/inside.rs#L9)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__calls["module calls"]:::this
  crate__ikarita_reader_php__parse__inside["module inside"]
  crate__ikarita_reader_php__parse__members["module members"]
  crate__ikarita_reader_php__parse__calls -.-> crate__ikarita_reader_php__parse__inside
  crate__ikarita_reader_php__parse__calls -.-> crate__ikarita_reader_php__parse__members
  crate__ikarita_reader_php__parse__inside -.-> crate__ikarita_reader_php__parse__calls
  classDef this stroke-width:3px
```
