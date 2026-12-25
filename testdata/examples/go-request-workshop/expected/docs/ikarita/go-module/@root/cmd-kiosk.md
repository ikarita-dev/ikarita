---
type: Part
title: "Go package cmd/kiosk"
description: "The kiosk takes the bookings of the workshop."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/workshop`](../@root.md) › Go package `cmd/kiosk`

# Go package `cmd/kiosk`

- Kind: Go package
- Output: binary
- Code: [`cmd/kiosk/main.go`](../../../../cmd/kiosk/main.go)
- Tags: `gin`, `gorm`

## What it does

> The kiosk takes the bookings of the workshop.

## Entry points and pages

- REST `DELETE /…/kiosk/bookings/:id` · [`cmd/kiosk/main.go:31`](../../../../cmd/kiosk/main.go#L31)
- REST `GET /…/kiosk/bookings` · [`cmd/kiosk/main.go:29`](../../../../cmd/kiosk/main.go#L29)
- REST `GET /…/kiosk/lamps` · [`cmd/kiosk/main.go:32`](../../../../cmd/kiosk/main.go#L32)
- REST `POST /…/kiosk/bookings` · [`cmd/kiosk/main.go:30`](../../../../cmd/kiosk/main.go#L30)

## Uses

- [Go package `internal/models`](internal-models.md) · exact · Go import · [`cmd/kiosk/main.go:10`](../../../../cmd/kiosk/main.go#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_kiosk[["Go package cmd/kiosk · binary"]]:::this
  go_module___Aroot__internal_models[["Go package internal/models · library"]]
  go_module___Aroot__cmd_kiosk --> go_module___Aroot__internal_models
  classDef this stroke-width:3px
```
