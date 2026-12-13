---
type: Part
title: "Go module example.com/cobracmds"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `example.com/cobracmds`

# Go module `example.com/cobracmds`

- Kind: Go module
- Code: [`go.mod`](../../../go.mod)

## What it does

No description in the code.

## Entry points and pages

- CLI `report` · [Go package `internal/report`](@root/internal-report.md) · [`internal/report/report.go:8`](../../../internal/report/report.go#L8)
- CLI `shop import` · [Go package `cmd/shop`](@root/cmd-shop.md) · [`cmd/shop/import.go:6`](../../../cmd/shop/import.go#L6)
- CLI `shop orders export` · [Go package `cmd/shop`](@root/cmd-shop.md) · [`cmd/shop/main.go:11`](../../../cmd/shop/main.go#L11)
- CLI `tools cache` · [Go package `cmd/tools`](@root/cmd-tools.md) · [`cmd/tools/main.go:13`](../../../cmd/tools/main.go#L13)
- CLI `tools cache clear` · [Go package `cmd/tools`](@root/cmd-tools.md) · [`cmd/tools/main.go:17`](../../../cmd/tools/main.go#L17)
- CLI `tools sync` · [Go package `cmd/tools`](@root/cmd-tools.md) · [`cmd/tools/main.go:20`](../../../cmd/tools/main.go#L20)
- CLI `tools sync clear` · [Go package `cmd/tools`](@root/cmd-tools.md) · [`cmd/tools/main.go:17`](../../../cmd/tools/main.go#L17)
- CLI `tools sync clear cache` · [Go package `cmd/tools`](@root/cmd-tools.md) · [`cmd/tools/main.go:13`](../../../cmd/tools/main.go#L13)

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
  subgraph go_module___Aroot ["Go module example.com/cobracmds"]
    go_module___Aroot__cmd_shop[["Go package cmd/shop · binary"]]
    go_module___Aroot__cmd_tools[["Go package cmd/tools · binary"]]
    go_module___Aroot__internal_report[["Go package internal/report · library"]]
  end
  go_module___Aroot__cmd_tools --> go_module___Aroot__internal_report
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `cmd/shop`](@root/cmd-shop.md) · binary · Command shop runs the tools of the shop. · uses 0, used by 0
- [Go package `cmd/tools`](@root/cmd-tools.md) · binary · Command tools holds the small tools of the staff. · uses 1, used by 0

### Row 2

- [Go package `internal/report`](@root/internal-report.md) · library · Package report makes the report of the day. · uses 0, used by 1
