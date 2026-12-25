---
type: Part
title: "Go module example.com/chiroutes"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `example.com/chiroutes`

# Go module `example.com/chiroutes`

- Kind: Go module
- Code: [`go.mod`](../../../go.mod)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /metrics` · [Go package `api`](@root/api.md) · [`api/router.go:34`](../../../api/router.go#L34)
- REST `CONNECT /admin/tunnel` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:23`](../../../admin/admin.go#L23)
- REST `DELETE /admin/stock/{id}` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:25`](../../../admin/admin.go#L25)
- REST `DELETE /orders/{id}` · [Go package `api`](@root/api.md) · [`api/router.go:32`](../../../api/router.go#L32)
- REST `GET /admin/health` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:27`](../../../admin/admin.go#L27)
- REST `GET /admin/report` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:34`](../../../admin/admin.go#L34)
- REST `GET /admin/report/day` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:36`](../../../admin/admin.go#L36)
- REST `GET /admin/reports/month` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:41`](../../../admin/admin.go#L41)
- REST `GET /admin/reports/week` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:40`](../../../admin/admin.go#L40)
- REST `GET /admin/v1/users` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:30`](../../../admin/admin.go#L30)
- REST `GET /admin/v1/users/{id}/*` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:31`](../../../admin/admin.go#L31)
- REST `GET /orders/{id}` · [Go package `api`](@root/api.md) · [`api/router.go:31`](../../../api/router.go#L31)
- REST `GET /products` · [Go package `api`](@root/api.md) · [`api/router.go:28`](../../../api/router.go#L28)
- REST `HEAD /admin/stock` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:21`](../../../admin/admin.go#L21)
- REST `OPTIONS /admin/stock` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:22`](../../../admin/admin.go#L22)
- REST `PATCH /admin/stock/{id}` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:20`](../../../admin/admin.go#L20)
- REST `POST /orders` · [Go package `api`](@root/api.md) · [`api/router.go:30`](../../../api/router.go#L30)
- REST `PURGE /admin/cache` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:26`](../../../admin/admin.go#L26)
- REST `PUT /admin/stock` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:19`](../../../admin/admin.go#L19)
- REST `TRACE /admin/trace` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:24`](../../../admin/admin.go#L24)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 2 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph go_module___Aroot ["Go module example.com/chiroutes"]
    go_module___Aroot__admin[["Go package admin · library"]]
    go_module___Aroot__api[["Go package api · library"]]
  end
  go_module___Aroot__api --> go_module___Aroot__admin
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `api`](@root/api.md) · library · Package api is the router of the web shop. · uses 1, used by 0

### Row 2

- [Go package `admin`](@root/admin.md) · library · Package admin is the router of the staff. · uses 0, used by 1
