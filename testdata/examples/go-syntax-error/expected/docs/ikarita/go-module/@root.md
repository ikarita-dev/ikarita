---
type: Part
title: "Go module example.com/scanner"
description: "Package scanner reads the tokens of a text."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `example.com/scanner`

# Go module `example.com/scanner`

- Kind: Go module
- Code: [`go.mod`](../../../go.mod)

## What it does

> Package scanner reads the tokens of a text.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 6 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph go_module___Aroot ["Go module example.com/scanner"]
    go_module___Aroot___Aroot[["Go package . · library"]]
    go_module___Aroot__afterimports[["Go package afterimports · library"]]
    go_module___Aroot__inclause[["Go package inclause · library"]]
    go_module___Aroot__inimports[["Go package inimports · library"]]
    go_module___Aroot__notutf8[["Go package notutf8 · library"]]
    go_module___Aroot__tokens[["Go package tokens · library"]]
  end
  go_module___Aroot___Aroot --> go_module___Aroot__tokens
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `.`](@root/@root.md) · library · Package scanner reads the tokens of a text. · uses 1, used by 0
- [Go package `afterimports`](@root/afterimports.md) · library · Package afterimports reads the tokens after the imports. · uses 0, used by 0
- [Go package `inclause`](@root/inclause.md) · library · No description in the code. · uses 0, used by 0
- [Go package `inimports`](@root/inimports.md) · library · No description in the code. · uses 0, used by 0
- [Go package `notutf8`](@root/notutf8.md) · library · No description in the code. · uses 0, used by 0

### Row 2

- [Go package `tokens`](@root/tokens.md) · library · Package tokens has the tokens. · uses 0, used by 1
