---
type: Part
title: "Go package internal/pages"
description: "Package pages shows the templates of the workshop."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/workshop`](../@root.md) › Go package `internal/pages`

# Go package `internal/pages`

- Kind: Go package
- Output: library
- Code: [`internal/pages/pages.go`](../../../../internal/pages/pages.go)

## What it does

> Package pages shows the templates of the workshop.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Go package `cmd/desk`](cmd-desk.md) · exact · Go import · [`cmd/desk/main.go:11`](../../../../cmd/desk/main.go#L11)

## Addresses to check

- `pages.go`: `/`, `/tools`

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_desk[["Go package cmd/desk · binary"]]
  go_module___Aroot__internal_pages[["Go package internal/pages · library"]]:::this
  go_module___Aroot__cmd_desk --> go_module___Aroot__internal_pages
  classDef this stroke-width:3px
```
