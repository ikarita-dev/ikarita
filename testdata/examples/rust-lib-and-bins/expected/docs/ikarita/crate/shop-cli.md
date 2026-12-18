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

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 7 parts inside, 0 related parts outside and 0 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [binary `src/bin/shop-migrate.rs`](shop-cli/binary-shop-migrate.md) · Moves the data of the shop to a new format. · uses 0, used by 0
- [binary `src/main.rs`](shop-cli/binary-shop-cli.md) · Runs the shop command line. · uses 0, used by 0
- [module `shop-cli::args`](shop-cli/args.md) · Reads the arguments of the command line. · uses 0, used by 0
- [module `shop-cli::cli`](shop-cli/cli.md) · The parts that the library and the command share. · uses 0, used by 0
- [module `shop-cli::commands`](shop-cli/commands.md) · The commands that a person can run. · uses 0, used by 0
- [module `shop-cli::plan`](shop-cli/plan.md) · Plans the work of one run. · uses 0, used by 0

### Row 2

- [module `shop-cli~shop-migrate::plan`](shop-cli/@shop-migrate/plan.md) · Plans the steps of one migration. · uses 0, used by 0
