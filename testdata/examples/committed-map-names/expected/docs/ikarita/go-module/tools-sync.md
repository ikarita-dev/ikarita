---
type: Part
title: "Go module tools/sync"
description: "Package sync copies the names."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `tools/sync`

# Go module `tools/sync`

- Kind: Go module
- Code: [`tools/sync/go.mod`](../../../tools/sync/go.mod)

## What it does

> Package sync copies the names.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 3 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph go_module__tools_sync ["Go module tools/sync"]
    go_module__tools_sync___Aroot[["Go package . · library"]]
    go_module__tools_sync__cmd_shop_T2dsync[["Go package cmd/shop-sync · binary"]]
    go_module__tools_sync__internal_supplier[["Go package internal/supplier · library"]]
  end
  go_module__tools_sync__cmd_shop_T2dsync --> go_module__tools_sync__internal_supplier
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `tools/sync`](tools-sync/@root.md) · library · Package sync copies the names. · uses 0, used by 0
- [Go package `tools/sync/cmd/shop-sync`](tools-sync/cmd-shop~2dsync.md) · binary · Command shop-sync runs the copy. · uses 1, used by 0

### Row 2

- [Go package `tools/sync/internal/supplier`](tools-sync/internal-supplier.md) · library · Package supplier reads the names of the supplier. · uses 0, used by 1
