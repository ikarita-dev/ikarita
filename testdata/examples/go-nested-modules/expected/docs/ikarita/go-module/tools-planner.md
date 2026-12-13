---
type: Part
title: "Go module tools/planner"
description: "Command planner prints the plan of the garden."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `tools/planner`

# Go module `tools/planner`

- Kind: Go module
- Code: [`tools/planner/go.mod`](../../../tools/planner/go.mod)

## What it does

> Command planner prints the plan of the garden.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 2 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph go_module__tools_planner ["Go module tools/planner"]
    go_module__tools_planner___Aroot[["Go package . · binary"]]
    go_module__tools_planner__layout[["Go package layout · library"]]
  end
  go_module__tools_planner___Aroot --> go_module__tools_planner__layout
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `tools/planner`](tools-planner/@root.md) · binary · Command planner prints the plan of the garden. · uses 1, used by 0

### Row 2

- [Go package `tools/planner/layout`](tools-planner/layout.md) · library · Package layout draws the beds in rows. · uses 0, used by 1
