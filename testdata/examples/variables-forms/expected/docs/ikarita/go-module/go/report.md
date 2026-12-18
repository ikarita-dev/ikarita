---
type: Part
title: "Go package go/report"
description: "Package report reads each form of a variable."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `go`](../go.md) › Go package `go/report`

# Go package `go/report`

- Kind: Go package
- Output: library
- Code: [`go/report/report.go`](../../../../go/report/report.go)

## What it does

> Package report reads each form of a variable.

## Entry points and pages

None.

## Uses

- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · package `github.com/stripe/stripe-go/v82/customer` · [`go/report/report.go:7`](../../../../go/report/report.go#L7)

## Used by

- [Go package `go`](@root.md) · exact · Go import · [`go/main.go:4`](../../../../go/main.go#L4)

## Neighbours

```mermaid
flowchart TB
  go_module__go___Aroot[["Go package . · binary"]]
  go_module__go__report[["Go package report · library"]]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  go_module__go___Aroot --> go_module__go__report
  go_module__go__report --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
