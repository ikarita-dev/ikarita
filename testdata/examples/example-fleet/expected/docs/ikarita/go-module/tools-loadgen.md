---
type: Part
title: "Go module tools/loadgen"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `tools/loadgen`

# Go module `tools/loadgen`

- Kind: Go module
- Code: [`tools/loadgen/go.mod`](../../../tools/loadgen/go.mod)

## What it does

No description in the code.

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
  subgraph go_module__tools_loadgen ["Go module tools/loadgen"]
    go_module__tools_loadgen__cmd_loadgen[["Go package cmd/loadgen · binary"]]
    go_module__tools_loadgen__internal_plan[["Go package internal/plan · library"]]
  end
  go_module__tools_loadgen__cmd_loadgen --> go_module__tools_loadgen__internal_plan
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `tools/loadgen/cmd/loadgen`](tools-loadgen/cmd-loadgen.md) · binary · Command loadgen sends many made-up trips to a test copy of the fleet. · uses 1, used by 0

### Row 2

- [Go package `tools/loadgen/internal/plan`](tools-loadgen/internal-plan.md) · library · No description in the code. · uses 0, used by 1
