---
type: Part
title: "Go module example.com/netroutes"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `example.com/netroutes`

# Go module `example.com/netroutes`

- Kind: Go module
- Code: [`go.mod`](../../../go.mod)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /ping` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:24`](../../../admin/admin.go#L24)
- REST `ANY /staff/report` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:25`](../../../admin/admin.go#L25)
- REST `ANY /static/` · [Go package `api`](@root/api.md) · [`api/api.go:8`](../../../api/api.go#L8)
- REST `ANY /unknown` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:27`](../../../admin/admin.go#L27)
- REST `ANY example.com/health` · [Go package `api`](@root/api.md) · [`api/api.go:11`](../../../api/api.go#L11)
- REST `DELETE /orders/{id}` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:23`](../../../admin/admin.go#L23)
- REST `GET /products/{id}` · [Go package `api`](@root/api.md) · [`api/api.go:7`](../../../api/api.go#L7)
- REST `POST /orders/{id}/refund` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:21`](../../../admin/admin.go#L21)
- REST `get /orders` · [Go package `admin`](@root/admin.md) · [`admin/admin.go:19`](../../../admin/admin.go#L19)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 2 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph go_module___Aroot ["Go module example.com/netroutes"]
    go_module___Aroot__admin[["Go package admin · library"]]
    go_module___Aroot__api[["Go package api · library"]]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `admin`](@root/admin.md) · library · Package admin answers the requests of the staff. · uses 0, used by 0
- [Go package `api`](@root/api.md) · library · Package api answers the requests of the web shop. · uses 0, used by 0
