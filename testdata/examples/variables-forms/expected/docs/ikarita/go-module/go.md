---
type: Part
title: "Go module go"
description: "Command forms reads each form of a variable in Go."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `go`

# Go module `go`

- Kind: Go module
- Code: [`go/go.mod`](../../../go/go.mod)

## What it does

> Command forms reads each form of a variable in Go.

## Entry points and pages

None.

## Uses

- [payment service `Stripe`](../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`go/report/report.go:7`](../../../go/report/report.go#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  go_module__go{{"Go module go"}}:::this
  outside_service__service_stripe[/"payment service Stripe"/]
  go_module__go --> outside_service__service_stripe
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph go_module__go ["Go module go"]
    go_module__go___Aroot[["Go package . · binary"]]
    go_module__go__report[["Go package report · library"]]
  end
  go_module__go___Aroot --> go_module__go__report
  go_module__go__report --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `go`](go/@root.md) · binary · Command forms reads each form of a variable in Go. · uses 1, used by 0

### Row 2

- [Go package `go/report`](go/report.md) · library · Package report reads each form of a variable. · uses 1, used by 1
