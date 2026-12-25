---
type: Part
title: "Go package internal/store"
description: "Package store reads and writes the tables of the workshop."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/workshop`](../@root.md) › Go package `internal/store`

# Go package `internal/store`

- Kind: Go package
- Output: library
- Code: [`internal/store/tools.sql.go`](../../../../internal/store/tools.sql.go)

## What it does

> Package store reads and writes the tables of the workshop.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Go package `cmd/desk`](cmd-desk.md) · exact · Go import · [`cmd/desk/main.go:14`](../../../../cmd/desk/main.go#L14)

## Addresses to check

- `db.go`: `/admin/export/{table}`, `/tools/{id}`
- `tools.sql.go`: `/admin`, `/tools`, `/tools/{id}`

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_desk[["Go package cmd/desk · binary"]]
  go_module___Aroot__internal_store[["Go package internal/store · library"]]:::this
  go_module___Aroot__cmd_desk --> go_module___Aroot__internal_store
  classDef this stroke-width:3px
```
