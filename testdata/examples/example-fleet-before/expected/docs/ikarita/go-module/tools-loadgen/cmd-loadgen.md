---
type: Part
title: "Go package tools/loadgen/cmd/loadgen"
description: "Command loadgen sends many made-up trips to a test copy of the fleet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `tools/loadgen`](../tools-loadgen.md) › Go package `tools/loadgen/cmd/loadgen`

# Go package `tools/loadgen/cmd/loadgen`

- Kind: Go package
- Output: binary
- Code: [`tools/loadgen/cmd/loadgen/main.go`](../../../../tools/loadgen/cmd/loadgen/main.go)

## What it does

> Command loadgen sends many made-up trips to a test copy of the fleet.

## Entry points and pages

None.

## Uses

- [Go package `tools/loadgen/internal/plan`](internal-plan.md) · exact · Go import · [`tools/loadgen/cmd/loadgen/main.go:7`](../../../../tools/loadgen/cmd/loadgen/main.go#L7)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  go_module__tools_loadgen__cmd_loadgen[["Go package cmd/loadgen · binary"]]:::this
  go_module__tools_loadgen__internal_plan[["Go package internal/plan · library"]]
  go_module__tools_loadgen__cmd_loadgen --> go_module__tools_loadgen__internal_plan
  classDef this stroke-width:3px
```
