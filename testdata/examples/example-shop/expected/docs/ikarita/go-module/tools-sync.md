---
type: Part
title: "Go module tools/sync"
description: "Package sync copies the product list of the supplier into the shop each night."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `tools/sync`

# Go module `tools/sync`

- Kind: Go module
- Code: [`tools/sync/go.mod`](../../../tools/sync/go.mod)

## What it does

> Package sync copies the product list of the supplier into the shop each night.

## Entry points and pages

- CLI `sync` · [Go package `tools/sync/cmd/sync`](tools-sync/cmd-sync.md) · [`tools/sync/cmd/sync/main.go:14`](../../../tools/sync/cmd/sync/main.go#L14)

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 5 parts inside, 0 related parts outside and 4 relations.

```mermaid
flowchart TB
  subgraph go_module__tools_sync ["Go module tools/sync"]
    go_module__tools_sync___Aroot[["Go package . · library"]]
    go_module__tools_sync__cmd_sync[["Go package cmd/sync · binary"]]
    go_module__tools_sync__internal_diff[["Go package internal/diff · library"]]
    go_module__tools_sync__internal_shopapi[["Go package internal/shopapi · library"]]
    go_module__tools_sync__internal_supplier[["Go package internal/supplier · library"]]
  end
  go_module__tools_sync__cmd_sync --> go_module__tools_sync___Aroot
  go_module__tools_sync__cmd_sync --> go_module__tools_sync__internal_diff
  go_module__tools_sync__cmd_sync --> go_module__tools_sync__internal_shopapi
  go_module__tools_sync__cmd_sync --> go_module__tools_sync__internal_supplier
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `tools/sync/cmd/sync`](tools-sync/cmd-sync.md) · binary · Command sync runs the copy of the product list of the supplier, each night. · uses 4, used by 0

### Row 2

- [Go package `tools/sync`](tools-sync/@root.md) · library · Package sync copies the product list of the supplier into the shop each night. · uses 0, used by 1
- [Go package `tools/sync/internal/diff`](tools-sync/internal-diff.md) · library · Package diff compares the product list of the shop with the list of the supplier. · uses 0, used by 1
- [Go package `tools/sync/internal/shopapi`](tools-sync/internal-shopapi.md) · library · No description in the code. · uses 0, used by 1
- [Go package `tools/sync/internal/supplier`](tools-sync/internal-supplier.md) · library · Package supplier reads the product list of the supplier. · uses 0, used by 1
