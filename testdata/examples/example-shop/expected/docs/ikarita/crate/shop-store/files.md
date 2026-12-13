---
type: Part
title: "module shop-store::files"
description: "Reads and writes the files of the bucket."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `shop-store`](../shop-store.md) › module `shop-store::files`

# module `shop-store::files`

- Kind: module
- Code: [`crates/shop-store/src/lib.rs:10`](../../../../crates/shop-store/src/lib.rs#L10)

## What it does

> Reads and writes the files of the bucket.

## Entry points and pages

None.

## Uses

- [R2 bucket `shop-files`](../../data-store/r2-shop-files.md) · exact · binding `FILES` · [`crates/shop-store/src/lib.rs:15`](../../../../crates/shop-store/src/lib.rs#L15)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__shop_store__files["module files"]:::this
  data_store__r2_shop_files[("R2 bucket shop-files")]:::outside
  crate__shop_store__files --> data_store__r2_shop_files
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
