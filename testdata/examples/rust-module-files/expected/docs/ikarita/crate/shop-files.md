---
type: Part
title: "crate shop-files"
description: "The files of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shop-files`

# crate `shop-files`

- Kind: crate
- Output: library
- Code: [`src/lib.rs`](../../../src/lib.rs)

## What it does

> The files of the shop.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 4 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__shop_files ["crate shop-files · library"]
    crate__shop_files__billing["module billing"]
    crate__shop_files__cycle["module cycle"]
    crate__shop_files__orders["module orders"]
    crate__shop_files__stock["module stock"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `shop-files::billing`](shop-files/billing.md) · The bills, in a folder with mod.rs. · uses 0, used by 0
- [module `shop-files::cycle`](shop-files/cycle.md) · A module that names its own file again. · uses 0, used by 0
- [module `shop-files::orders`](shop-files/orders.md) · The orders, in their own file. · uses 0, used by 0
- [module `shop-files::stock`](shop-files/stock.md) · The stock: this file wins over stock/mod.rs. · uses 0, used by 0
