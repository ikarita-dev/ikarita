---
type: Part
title: "module ikarita-reader-php::request::not_followed"
description: "Says in one sentence which addresses the list of a CakePHP or Laravel class can miss, for example the ones that use a table only through an association."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../request.md) › module `ikarita-reader-php::request::not_followed`

# module `ikarita-reader-php::request::not_followed`

- Kind: module
- Code: [`crates/reader-php/src/request/not_followed.rs`](../../../../../crates/reader-php/src/request/not_followed.rs)

## What it does

The description file:

> Says in one sentence which addresses the list of a CakePHP or Laravel class can miss, for example the ones that use a table only through an association.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 2ea6a64. The code changed after this text.

The doc comment:

> What the path of a request leaves out in a CakePHP app and in a Laravel app (33b, D788): a person who reads the addresses of a class must know that one can be missing.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-php/src/request/not_followed.rs:3`](../../../../../crates/reader-php/src/request/not_followed.rs#L3)
- [module `ikarita-reader-php::apps`](../apps.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/not_followed.rs:6`](../../../../../crates/reader-php/src/request/not_followed.rs#L6)
- [module `ikarita-reader-php::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/not_followed.rs:7`](../../../../../crates/reader-php/src/request/not_followed.rs#L7)
- [module `ikarita-reader-php::request::livewire`](livewire.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/not_followed.rs:5`](../../../../../crates/reader-php/src/request/not_followed.rs#L5)

Indirect: 20 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::facts`](../facts.md) · approximate · path in the code · [`crates/reader-php/src/facts.rs:211`](../../../../../crates/reader-php/src/facts.rs#L211)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__apps["module apps"]:::outside
  crate__ikarita_reader_php__facts["module facts"]:::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__request__livewire["module livewire"]
  crate__ikarita_reader_php__request__not_Ufollowed["module not_followed"]:::this
  crate__ikarita_reader_php__facts -.-> crate__ikarita_reader_php__request__not_Ufollowed
  crate__ikarita_reader_php__request__not_Ufollowed -.-> crate__ikarita_model
  crate__ikarita_reader_php__request__not_Ufollowed -.-> crate__ikarita_reader_php__apps
  crate__ikarita_reader_php__request__not_Ufollowed -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__request__not_Ufollowed -.-> crate__ikarita_reader_php__request__livewire
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
