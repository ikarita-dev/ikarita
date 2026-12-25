---
type: Part
title: "Go package internal/views"
description: "Package views has the pages that templ makes."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/workshop`](../@root.md) › Go package `internal/views`

# Go package `internal/views`

- Kind: Go package
- Output: library
- Code: [`internal/views/member_templ.go`](../../../../internal/views/member_templ.go)

## What it does

> Package views has the pages that templ makes.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Go package `cmd/desk`](cmd-desk.md) · exact · Go import · [`cmd/desk/tools.go:9`](../../../../cmd/desk/tools.go#L9)

## Addresses to check

- `frame.templ`: `/loans/members/{id}`
- `member.templ`: `/loans/members/{id}`

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_desk[["Go package cmd/desk · binary"]]
  go_module___Aroot__internal_views[["Go package internal/views · library"]]:::this
  go_module___Aroot__cmd_desk --> go_module___Aroot__internal_views
  classDef this stroke-width:3px
```
