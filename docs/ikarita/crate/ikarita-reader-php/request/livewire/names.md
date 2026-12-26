---
type: Part
title: "module ikarita-reader-php::request::livewire::names"
description: "The names of the components of Livewire: the ones that the code registers, and the class and the view of a name (33b)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../../request.md) › [module `ikarita-reader-php::request::livewire`](../livewire.md) › module `ikarita-reader-php::request::livewire::names`

# module `ikarita-reader-php::request::livewire::names`

- Kind: module
- Code: [`crates/reader-php/src/request/livewire/names.rs`](../../../../../../crates/reader-php/src/request/livewire/names.rs)

## What it does

> The names of the components of Livewire: the ones that the code registers, and the class and the view of a name (33b).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`crates/reader-php/src/request/livewire/names.rs:5`](../../../../../../crates/reader-php/src/request/livewire/names.rs#L5)
- [module `ikarita-reader-php::child`](../../child.md) · approximate · `use` line · [`crates/reader-php/src/request/livewire/names.rs:8`](../../../../../../crates/reader-php/src/request/livewire/names.rs#L8)
- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/livewire/names.rs:9`](../../../../../../crates/reader-php/src/request/livewire/names.rs#L9)
- [module `ikarita-reader-php::paths`](../../paths.md) · approximate · `use` line · [`crates/reader-php/src/request/livewire/names.rs:10`](../../../../../../crates/reader-php/src/request/livewire/names.rs#L10)
- [module `ikarita-reader-php::run`](../../run.md) · approximate · `use` line · [`crates/reader-php/src/request/livewire/names.rs:11`](../../../../../../crates/reader-php/src/request/livewire/names.rs#L11)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__child["module child"]:::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__paths["module paths"]:::outside
  crate__ikarita_reader_php__request__livewire__names["module names"]:::this
  crate__ikarita_reader_php__run["module run"]:::outside
  crate__ikarita_reader_php__request__livewire__names -.-> crate__ikarita_model
  crate__ikarita_reader_php__request__livewire__names -.-> crate__ikarita_reader_php__child
  crate__ikarita_reader_php__request__livewire__names -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__request__livewire__names -.-> crate__ikarita_reader_php__paths
  crate__ikarita_reader_php__request__livewire__names -.-> crate__ikarita_reader_php__run
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
