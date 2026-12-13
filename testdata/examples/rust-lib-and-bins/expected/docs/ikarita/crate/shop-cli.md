---
type: Part
title: "crate shop-cli"
description: "The command line of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shop-cli`

# crate `shop-cli`

- Kind: crate
- Output: library, binary
- Code: [`src/lib.rs`](../../../src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The command line of the shop.

The doc comment:

> The library of the shop command line.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 5 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__shop_cli ["crate shop-cli · library, binary"]
    crate__shop_cli__args["module args"]
    crate__shop_cli__cli["module cli"]
    crate__shop_cli__commands["module commands"]
    crate__shop_cli__plan["module plan"]
    crate__shop_cli___Ashop_migrate__plan["module plan"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `shop-cli::args`](shop-cli/args.md) · Reads the arguments of the command line. · uses 0, used by 0
- [module `shop-cli::cli`](shop-cli/cli.md) · The parts that the library and the command share. · uses 0, used by 0
- [module `shop-cli::commands`](shop-cli/commands.md) · The commands that a person can run. · uses 0, used by 0
- [module `shop-cli::plan`](shop-cli/plan.md) · Plans the work of one run. · uses 0, used by 0
- [module `shop-cli~shop-migrate::plan`](shop-cli/@shop-migrate/plan.md) · Plans the steps of one migration. · uses 0, used by 0
