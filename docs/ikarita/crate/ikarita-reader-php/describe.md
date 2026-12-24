---
type: Part
title: "module ikarita-reader-php::describe"
description: "Takes the description of a PHP file or App from its code, and refuses the texts of a framework skeleton."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::describe`

# module `ikarita-reader-php::describe`

- Kind: module
- Code: [`crates/reader-php/src/describe.rs`](../../../../crates/reader-php/src/describe.rs)

## What it does

> Takes the description of a PHP file or App from its code, and refuses the texts of a framework skeleton.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit f1bf27a.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/describe.rs:1`](../../../../crates/reader-php/src/describe.rs#L1)
- [module `ikarita-reader-php::composer`](composer.md) · approximate · `use` line · [`crates/reader-php/src/describe.rs:3`](../../../../crates/reader-php/src/describe.rs#L3)
- [module `ikarita-reader-php::parse`](parse.md) · approximate · `use` line · [`crates/reader-php/src/describe.rs:4`](../../../../crates/reader-php/src/describe.rs#L4)
- [module `ikarita-reader-php::paths`](paths.md) · approximate · `use` line · [`crates/reader-php/src/describe.rs:5`](../../../../crates/reader-php/src/describe.rs#L5)

Indirect: 19 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::parts`](parts.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parts.rs:10`](../../../../crates/reader-php/src/parts.rs#L10)

Indirect: 24 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__composer["module composer"]
  crate__ikarita_reader_php__describe["module describe"]:::this
  crate__ikarita_reader_php__parse["module parse"]
  crate__ikarita_reader_php__parts["module parts"]
  crate__ikarita_reader_php__paths["module paths"]
  crate__ikarita_reader_php__describe -.-> crate__ikarita_model
  crate__ikarita_reader_php__describe -.-> crate__ikarita_reader_php__composer
  crate__ikarita_reader_php__describe -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__describe -.-> crate__ikarita_reader_php__paths
  crate__ikarita_reader_php__parts -.-> crate__ikarita_reader_php__describe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
