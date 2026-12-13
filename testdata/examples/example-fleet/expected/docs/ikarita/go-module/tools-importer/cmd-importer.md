---
type: Part
title: "Go package tools/importer/cmd/importer"
description: "Command importer reads the trips of a partner and sends them to the fleet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `tools/importer`](../tools-importer.md) › Go package `tools/importer/cmd/importer`

# Go package `tools/importer/cmd/importer`

- Kind: Go package
- Output: binary
- Code: [`tools/importer/cmd/importer/main.go`](../../../../tools/importer/cmd/importer/main.go)

## What it does

> Command importer reads the trips of a partner and sends them to the fleet.

## Entry points and pages

None.

## Uses

- [Go package `tools/importer/internal/parse`](internal-parse.md) · exact · Go import · [`tools/importer/cmd/importer/main.go:7`](../../../../tools/importer/cmd/importer/main.go#L7)
- [Go package `tools/importer/internal/send`](internal-send.md) · exact · Go import · [`tools/importer/cmd/importer/main.go:8`](../../../../tools/importer/cmd/importer/main.go#L8)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  go_module__tools_importer__cmd_importer[["Go package cmd/importer · binary"]]:::this
  go_module__tools_importer__internal_parse[["Go package internal/parse · library"]]
  go_module__tools_importer__internal_send[["Go package internal/send · library"]]
  go_module__tools_importer__cmd_importer --> go_module__tools_importer__internal_parse
  go_module__tools_importer__cmd_importer --> go_module__tools_importer__internal_send
  classDef this stroke-width:3px
```
