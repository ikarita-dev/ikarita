---
type: Part
title: "module ikarita-reader-php::parse::value"
description: "The value of a PHP expression as data: a text with a mark for each part that is not fixed, a class, a list, a closure, or a chain of calls."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::value`

# module `ikarita-reader-php::parse::value`

- Kind: module
- Code: [`crates/reader-php/src/parse/value.rs`](../../../../../crates/reader-php/src/parse/value.rs)

## What it does

> The value of a PHP expression as data: a text with a mark for each part that is not fixed, a class, a list, a closure, or a chain of calls.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 41f3510.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-php/src/parse/value.rs:3`](../../../../../crates/reader-php/src/parse/value.rs#L3)

## Used by

- [module `ikarita-reader-php::parse::annotation`](annotation.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/annotation.rs:3`](../../../../../crates/reader-php/src/parse/annotation.rs#L3)
- [module `ikarita-reader-php::parse::eval`](eval.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-php/src/parse/eval.rs:6`](../../../../../crates/reader-php/src/parse/eval.rs#L6)
- [module `ikarita-reader-php::parse::inside`](inside.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/parse/inside/layout.rs:7`](../../../../../crates/reader-php/src/parse/inside/layout.rs#L7)
- [module `ikarita-reader-php::parse::members`](members.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/members.rs:6`](../../../../../crates/reader-php/src/parse/members.rs#L6)
- [module `ikarita-reader-php::parse::script`](script.md) · approximate · `use` line · [`crates/reader-php/src/parse/script.rs:8`](../../../../../crates/reader-php/src/parse/script.rs#L8)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__parse__annotation["module annotation"]
  crate__ikarita_reader_php__parse__eval["module eval"]
  crate__ikarita_reader_php__parse__inside["module inside"]
  crate__ikarita_reader_php__parse__members["module members"]
  crate__ikarita_reader_php__parse__script["module script"]
  crate__ikarita_reader_php__parse__value["module value"]:::this
  crate__ikarita_reader_php__parse__annotation -.-> crate__ikarita_reader_php__parse__value
  crate__ikarita_reader_php__parse__eval -.-> crate__ikarita_reader_php__parse__value
  crate__ikarita_reader_php__parse__inside -.-> crate__ikarita_reader_php__parse__value
  crate__ikarita_reader_php__parse__members -.-> crate__ikarita_reader_php__parse__value
  crate__ikarita_reader_php__parse__script -.-> crate__ikarita_reader_php__parse__value
  crate__ikarita_reader_php__parse__value -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
