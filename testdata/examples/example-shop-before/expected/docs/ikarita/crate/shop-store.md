---
type: Part
title: "crate shop-store"
description: "Reads and writes orders, products and files."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shop-store`

# crate `shop-store`

- Kind: crate
- Output: library
- Code: [`crates/shop-store/src/lib.rs`](../../../crates/shop-store/src/lib.rs)
- Tags: `worker`

## What it does

The `description` in `Cargo.toml`: Reads and writes orders, products and files.

The doc comment:

> Reads and writes orders, products and files. It is the only crate that
> knows the tables of the database.

## Entry points and pages

None.

## Uses

- [crate `shop-core`](shop-core.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/shop-store/Cargo.toml:9`](../../../crates/shop-store/Cargo.toml#L9)
- [D1 database `shop-production`](../data-store/d1-shop-production.md) · exact · 3 relations of parts inside · [`crates/shop-store/src/migrate.rs:8`](../../../crates/shop-store/src/migrate.rs#L8)
- [R2 bucket `shop-files`](../data-store/r2-shop-files.md) · exact · 1 relation of a part inside · [`crates/shop-store/src/lib.rs:15`](../../../crates/shop-store/src/lib.rs#L15)

## Used by

- [crate `shop-admin`](shop-admin.md) · exact · Cargo dependency · [`crates/shop-admin/Cargo.toml:10`](../../../crates/shop-admin/Cargo.toml#L10)
- [crate `shop-api`](shop-api.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/shop-api/Cargo.toml:13`](../../../crates/shop-api/Cargo.toml#L13)
- [crate `shop-cli`](shop-cli.md) · exact · Cargo dependency · [`crates/shop-cli/Cargo.toml:15`](../../../crates/shop-cli/Cargo.toml#L15)
- [crate `shop-legacy-export`](shop-legacy-export.md) · exact · Cargo dependency · [`crates/shop-legacy-export/Cargo.toml:9`](../../../crates/shop-legacy-export/Cargo.toml#L9)

## Neighbours

```mermaid
flowchart TB
  crate__shop_admin("crate shop-admin · desktop app")
  crate__shop_api("crate shop-api · Worker")
  crate__shop_cli("crate shop-cli · binary")
  crate__shop_core("crate shop-core · library")
  crate__shop_legacy_export("crate shop-legacy-export · binary")
  crate__shop_store("crate shop-store · library"):::this
  data_store__d1_shop_production[("D1 database shop-production")]
  data_store__r2_shop_files[("R2 bucket shop-files")]
  crate__shop_admin --> crate__shop_store
  crate__shop_api --> crate__shop_store
  crate__shop_cli --> crate__shop_store
  crate__shop_legacy_export --> crate__shop_store
  crate__shop_store --> crate__shop_core
  crate__shop_store --> data_store__d1_shop_production
  crate__shop_store --> data_store__r2_shop_files
  classDef this stroke-width:3px
```

## Inside

This level has 4 parts inside, 3 related parts outside and 5 relations.

```mermaid
flowchart TB
  crate__shop_core("crate shop-core · library"):::outside
  data_store__d1_shop_production[("D1 database shop-production")]:::outside
  data_store__r2_shop_files[("R2 bucket shop-files")]:::outside
  subgraph crate__shop_store ["crate shop-store · library"]
    crate__shop_store__files["module files"]
    crate__shop_store__migrate["module migrate"]
    crate__shop_store__orders["module orders"]
    crate__shop_store__products["module products"]
  end
  crate__shop_store__files --> data_store__r2_shop_files
  crate__shop_store__migrate --> data_store__d1_shop_production
  crate__shop_store__orders -.-> crate__shop_core
  crate__shop_store__orders --> data_store__d1_shop_production
  crate__shop_store__products --> data_store__d1_shop_production
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `shop-store::files`](shop-store/files.md) · Reads and writes the files of the bucket. · uses 1, used by 0
- [module `shop-store::migrate`](shop-store/migrate.md) · No description in the code. · uses 1, used by 0
- [module `shop-store::orders`](shop-store/orders.md) · Reads and writes the orders. · uses 2, used by 0
- [module `shop-store::products`](shop-store/products.md) · Reads and writes the products. · uses 1, used by 0
