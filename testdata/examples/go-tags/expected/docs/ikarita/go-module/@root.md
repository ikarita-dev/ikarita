---
type: Part
title: "Go module example.com/tagged"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `example.com/tagged`

# Go module `example.com/tagged`

- Kind: Go module
- Code: [`go.mod`](../../../go.mod)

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

This level has 6 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph go_module___Aroot ["Go module example.com/tagged"]
    go_module___Aroot__agents[["Go package agents · library"]]
    go_module___Aroot__cli[["Go package cli · library"]]
    go_module___Aroot__helpers[["Go package helpers · library"]]
    go_module___Aroot__router[["Go package router · library"]]
    go_module___Aroot__store[["Go package store · library"]]
    go_module___Aroot__web[["Go package web · library"]]
  end
  go_module___Aroot__web --> go_module___Aroot__helpers
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `agents`](@root/agents.md) · library · Package agents offers tools to agents. · uses 0, used by 0
- [Go package `cli`](@root/cli.md) · library · Package cli has the commands of the terminal. · uses 0, used by 0
- [Go package `router`](@root/router.md) · library · Package router routes the requests with chi. · uses 0, used by 0
- [Go package `store`](@root/store.md) · library · Package store keeps the data in databases. · uses 0, used by 0
- [Go package `web`](@root/web.md) · library · Package web answers the requests of the browser. · uses 1, used by 0

### Row 2

- [Go package `helpers`](@root/helpers.md) · library · Package helpers has small helpers and no tag. · uses 0, used by 1
