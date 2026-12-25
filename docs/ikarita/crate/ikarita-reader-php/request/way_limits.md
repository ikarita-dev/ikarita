---
type: Part
title: "module ikarita-reader-php::request::way_limits"
description: "What the way of an address of a CakePHP or Laravel app does not follow (35a): the card of each address says it, also when the map found no gap."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../request.md) › module `ikarita-reader-php::request::way_limits`

# module `ikarita-reader-php::request::way_limits`

- Kind: module
- Code: [`crates/reader-php/src/request/way_limits.rs`](../../../../../crates/reader-php/src/request/way_limits.rs)

## What it does

> What the way of an address of a CakePHP or Laravel app does not follow (35a): the card of each address says it, also when the map found no gap.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-php/src/request/way_limits.rs:3`](../../../../../crates/reader-php/src/request/way_limits.rs#L3)

## Used by

- [module `ikarita-reader-php::facts`](../facts.md) · approximate · path in the code · [`crates/reader-php/src/facts.rs:178`](../../../../../crates/reader-php/src/facts.rs#L178)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__facts["module facts"]:::outside
  crate__ikarita_reader_php__request__way_Ulimits["module way_limits"]:::this
  crate__ikarita_reader_php__facts -.-> crate__ikarita_reader_php__request__way_Ulimits
  crate__ikarita_reader_php__request__way_Ulimits -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
