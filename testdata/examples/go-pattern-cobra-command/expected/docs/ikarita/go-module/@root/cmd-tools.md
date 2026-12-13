---
type: Part
title: "Go package cmd/tools"
description: "Command tools holds the small tools of the staff."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/cobracmds`](../@root.md) › Go package `cmd/tools`

# Go package `cmd/tools`

- Kind: Go package
- Output: binary
- Code: [`cmd/tools/main.go`](../../../../cmd/tools/main.go)
- Tags: `cobra`

## What it does

> Command tools holds the small tools of the staff.

## Entry points and pages

- CLI `tools cache` · [`cmd/tools/main.go:13`](../../../../cmd/tools/main.go#L13)
- CLI `tools cache clear` · [`cmd/tools/main.go:17`](../../../../cmd/tools/main.go#L17)
- CLI `tools sync` · [`cmd/tools/main.go:20`](../../../../cmd/tools/main.go#L20)
- CLI `tools sync clear` · [`cmd/tools/main.go:17`](../../../../cmd/tools/main.go#L17)
- CLI `tools sync clear cache` · [`cmd/tools/main.go:13`](../../../../cmd/tools/main.go#L13)

## Uses

- [Go package `internal/report`](internal-report.md) · exact · Go import · [`cmd/tools/main.go:7`](../../../../cmd/tools/main.go#L7)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_tools[["Go package cmd/tools · binary"]]:::this
  go_module___Aroot__internal_report[["Go package internal/report · library"]]
  go_module___Aroot__cmd_tools --> go_module___Aroot__internal_report
  classDef this stroke-width:3px
```
