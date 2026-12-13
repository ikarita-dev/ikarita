---
type: Part
title: "Go module tools/importer"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `tools/importer`

# Go module `tools/importer`

- Kind: Go module
- Code: [`tools/importer/go.mod`](../../../tools/importer/go.mod)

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

This level has 3 parts inside, 0 related parts outside and 2 relations.

```mermaid
flowchart TB
  subgraph go_module__tools_importer ["Go module tools/importer"]
    go_module__tools_importer__cmd_importer[["Go package cmd/importer · binary"]]
    go_module__tools_importer__internal_parse[["Go package internal/parse · library"]]
    go_module__tools_importer__internal_send[["Go package internal/send · library"]]
  end
  go_module__tools_importer__cmd_importer --> go_module__tools_importer__internal_parse
  go_module__tools_importer__cmd_importer --> go_module__tools_importer__internal_send
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `tools/importer/cmd/importer`](tools-importer/cmd-importer.md) · binary · Command importer reads the trips of a partner and sends them to the fleet. · uses 2, used by 0

### Row 2

- [Go package `tools/importer/internal/parse`](tools-importer/internal-parse.md) · library · No description in the code. · uses 0, used by 1
- [Go package `tools/importer/internal/send`](tools-importer/internal-send.md) · library · Package send sends the trips to the API of the fleet. · uses 0, used by 1
