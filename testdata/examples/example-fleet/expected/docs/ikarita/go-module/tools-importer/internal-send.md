---
type: Part
title: "Go package tools/importer/internal/send"
description: "Package send sends the trips to the API of the fleet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `tools/importer`](../tools-importer.md) › Go package `tools/importer/internal/send`

# Go package `tools/importer/internal/send`

- Kind: Go package
- Output: library
- Code: [`tools/importer/internal/send/send.go`](../../../../tools/importer/internal/send/send.go)

## What it does

> Package send sends the trips to the API of the fleet.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [Go package `tools/importer/cmd/importer`](cmd-importer.md) · exact · Go import · [`tools/importer/cmd/importer/main.go:8`](../../../../tools/importer/cmd/importer/main.go#L8)

## Neighbours

```mermaid
flowchart TB
  go_module__tools_importer__cmd_importer[["Go package cmd/importer · binary"]]
  go_module__tools_importer__internal_send[["Go package internal/send · library"]]:::this
  go_module__tools_importer__cmd_importer --> go_module__tools_importer__internal_send
  classDef this stroke-width:3px
```
