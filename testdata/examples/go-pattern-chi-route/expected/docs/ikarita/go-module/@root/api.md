---
type: Part
title: "Go package api"
description: "Package api is the router of the web shop."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/chiroutes`](../@root.md) › Go package `api`

# Go package `api`

- Kind: Go package
- Output: library
- Code: [`api/router.go`](../../../../api/router.go)
- Tags: `chi`

## What it does

> Package api is the router of the web shop.

## Entry points and pages

- REST `ANY /metrics` · [`api/router.go:34`](../../../../api/router.go#L34)
- REST `DELETE /orders/{id}` · [`api/router.go:32`](../../../../api/router.go#L32)
- REST `GET /orders/{id}` · [`api/router.go:31`](../../../../api/router.go#L31)
- REST `GET /products` · [`api/router.go:28`](../../../../api/router.go#L28)
- REST `POST /orders` · [`api/router.go:30`](../../../../api/router.go#L30)

## Uses

- [Go package `admin`](admin.md) · exact · Go import · [`api/router.go:9`](../../../../api/router.go#L9)

## Used by

None.

## Addresses to check

- `router.go`: `/admin/cache`, `/admin/health`, `/admin/report`, `/admin/report/day`, `/admin/reports/month`, `/admin/reports/week`, `/admin/stock`, `/admin/stock/{id}`, `/admin/trace`, `/admin/tunnel`, `/admin/v1/users`, `/admin/v1/users/{id}/*`, `/metrics`, `/orders`, `/orders/{id}`, `/products`

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__admin[["Go package admin · library"]]
  go_module___Aroot__api[["Go package api · library"]]:::this
  go_module___Aroot__api --> go_module___Aroot__admin
  classDef this stroke-width:3px
```
