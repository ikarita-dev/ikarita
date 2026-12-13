---
type: Part
title: "Go package internal/report"
description: "Package report makes the report of the day."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/cobracmds`](../@root.md) › Go package `internal/report`

# Go package `internal/report`

- Kind: Go package
- Output: library
- Code: [`internal/report/report.go`](../../../../internal/report/report.go)
- Tags: `cobra`

## What it does

> Package report makes the report of the day.

## Entry points and pages

- CLI `report` · [`internal/report/report.go:8`](../../../../internal/report/report.go#L8)

## Uses

None at this level.

## Used by

- [Go package `cmd/tools`](cmd-tools.md) · exact · Go import · [`cmd/tools/main.go:7`](../../../../cmd/tools/main.go#L7)

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_tools[["Go package cmd/tools · binary"]]
  go_module___Aroot__internal_report[["Go package internal/report · library"]]:::this
  go_module___Aroot__cmd_tools --> go_module___Aroot__internal_report
  classDef this stroke-width:3px
```
