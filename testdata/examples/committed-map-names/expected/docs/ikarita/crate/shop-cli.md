---
type: Part
title: "crate shop-cli"
description: "The library of the command-line tool."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shop-cli`

# crate `shop-cli`

- Kind: crate
- Output: library, binary
- Code: [`crates/shop-cli/src/lib.rs`](../../../crates/shop-cli/src/lib.rs)

## What it does

> The library of the command-line tool.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 3 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__shop_cli ["crate shop-cli · library, binary"]
    crate__shop_cli__binary_shop_migrate["binary shop-migrate"]
    crate__shop_cli__plan["module plan"]
    crate__shop_cli___Ashop_migrate__plan["module plan"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [binary `crates/shop-cli/src/bin/shop-migrate.rs`](shop-cli/binary-shop-migrate.md) · The migration tool. · uses 0, used by 0
- [module `shop-cli::plan`](shop-cli/plan.md) · The plan of the library. · uses 0, used by 0
- [module `shop-cli~shop-migrate::plan`](shop-cli/@shop-migrate/plan.md) · The plan of a migration. · uses 0, used by 0
