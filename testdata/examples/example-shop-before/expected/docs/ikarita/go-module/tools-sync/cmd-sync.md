---
type: Part
title: "Go package tools/sync/cmd/sync"
description: "Command sync runs the copy of the product list of the supplier, each night."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `tools/sync`](../tools-sync.md) › Go package `tools/sync/cmd/sync`

# Go package `tools/sync/cmd/sync`

- Kind: Go package
- Output: binary
- Code: [`tools/sync/cmd/sync/main.go`](../../../../tools/sync/cmd/sync/main.go)
- Tags: `cobra`

## What it does

> Command sync runs the copy of the product list of the supplier, each night.

## Entry points and pages

- CLI `sync` · [`tools/sync/cmd/sync/main.go:14`](../../../../tools/sync/cmd/sync/main.go#L14)

## Uses

- [Go package `tools/sync`](@root.md) · exact · Go import · [`tools/sync/cmd/sync/main.go:4`](../../../../tools/sync/cmd/sync/main.go#L4)
- [Go package `tools/sync/internal/diff`](internal-diff.md) · exact · Go import · [`tools/sync/cmd/sync/main.go:5`](../../../../tools/sync/cmd/sync/main.go#L5)
- [Go package `tools/sync/internal/shopapi`](internal-shopapi.md) · exact · Go import · [`tools/sync/cmd/sync/main.go:6`](../../../../tools/sync/cmd/sync/main.go#L6)
- [Go package `tools/sync/internal/supplier`](internal-supplier.md) · exact · Go import · [`tools/sync/cmd/sync/main.go:7`](../../../../tools/sync/cmd/sync/main.go#L7)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  go_module__tools_sync___Aroot[["Go package . · library"]]
  go_module__tools_sync__cmd_sync[["Go package cmd/sync · binary"]]:::this
  go_module__tools_sync__internal_diff[["Go package internal/diff · library"]]
  go_module__tools_sync__internal_shopapi[["Go package internal/shopapi · library"]]
  go_module__tools_sync__internal_supplier[["Go package internal/supplier · library"]]
  go_module__tools_sync__cmd_sync --> go_module__tools_sync___Aroot
  go_module__tools_sync__cmd_sync --> go_module__tools_sync__internal_diff
  go_module__tools_sync__cmd_sync --> go_module__tools_sync__internal_shopapi
  go_module__tools_sync__cmd_sync --> go_module__tools_sync__internal_supplier
  classDef this stroke-width:3px
```
