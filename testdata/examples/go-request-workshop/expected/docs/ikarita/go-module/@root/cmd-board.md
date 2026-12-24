---
type: Part
title: "Go package cmd/board"
description: "The board shows the news of the workshop on two old servers."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/workshop`](../@root.md) › Go package `cmd/board`

# Go package `cmd/board`

- Kind: Go package
- Output: binary
- Code: [`cmd/board/main.go`](../../../../cmd/board/main.go)
- Tags: `echo`, `gorilla/mux`

## What it does

> The board shows the news of the workshop on two old servers.

## Entry points and pages

- REST `GET /api/news` · [`cmd/board/main.go:16`](../../../../cmd/board/main.go#L16)
- REST `GET /board/today` · [`cmd/board/main.go:22`](../../../../cmd/board/main.go#L22)
- REST `HEAD /api/news` · [`cmd/board/main.go:16`](../../../../cmd/board/main.go#L16)
- REST `PUT /api/news/{id}` · [`cmd/board/main.go:17`](../../../../cmd/board/main.go#L17)

## Uses

- [Go package `internal/clock`](internal-clock.md) · exact · Go import · [`cmd/board/main.go:10`](../../../../cmd/board/main.go#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_board[["Go package cmd/board · binary"]]:::this
  go_module___Aroot__internal_clock[["Go package internal/clock · library"]]
  go_module___Aroot__cmd_board --> go_module___Aroot__internal_clock
  classDef this stroke-width:3px
```
