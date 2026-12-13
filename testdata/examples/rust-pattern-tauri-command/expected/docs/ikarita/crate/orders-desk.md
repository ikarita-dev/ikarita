---
type: Part
title: "crate orders-desk"
description: "The desktop app that shows the orders of the day."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `orders-desk`

# crate `orders-desk`

- Kind: crate
- Output: desktop app
- Code: [`src/main.rs`](../../../src/main.rs)
- Tags: `tauri`

## What it does

> The desktop app that shows the orders of the day.

## Entry points and pages

- Desktop `command close_order` · [module `orders-desk::commands`](orders-desk/commands.md) · [`src/commands.rs:13`](../../../src/commands.rs#L13)
- Desktop `command load_orders` · [`src/main.rs:6`](../../../src/main.rs#L6)
- Desktop `command print_order` · [module `orders-desk::commands`](orders-desk/commands.md) · [`src/commands.rs:6`](../../../src/commands.rs#L6)

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__orders_desk ["crate orders-desk · desktop app"]
    crate__orders_desk__commands["module commands"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `orders-desk::commands`](orders-desk/commands.md) · The commands of the window that print and close an order. · uses 0, used by 0
