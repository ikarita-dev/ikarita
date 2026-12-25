---
type: Part
title: "Go package admin"
description: "Package admin is the router of the staff."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/chiroutes`](../@root.md) › Go package `admin`

# Go package `admin`

- Kind: Go package
- Output: library
- Code: [`admin/admin.go`](../../../../admin/admin.go)
- Tags: `chi`

## What it does

> Package admin is the router of the staff.

## Entry points and pages

- REST `CONNECT /admin/tunnel` · [`admin/admin.go:23`](../../../../admin/admin.go#L23)
- REST `DELETE /admin/stock/{id}` · [`admin/admin.go:25`](../../../../admin/admin.go#L25)
- REST `GET /admin/health` · [`admin/admin.go:27`](../../../../admin/admin.go#L27)
- REST `GET /admin/report` · [`admin/admin.go:34`](../../../../admin/admin.go#L34)
- REST `GET /admin/report/day` · [`admin/admin.go:36`](../../../../admin/admin.go#L36)
- REST `GET /admin/reports/month` · [`admin/admin.go:41`](../../../../admin/admin.go#L41)
- REST `GET /admin/reports/week` · [`admin/admin.go:40`](../../../../admin/admin.go#L40)
- REST `GET /admin/v1/users` · [`admin/admin.go:30`](../../../../admin/admin.go#L30)
- REST `GET /admin/v1/users/{id}/*` · [`admin/admin.go:31`](../../../../admin/admin.go#L31)
- REST `HEAD /admin/stock` · [`admin/admin.go:21`](../../../../admin/admin.go#L21)
- REST `OPTIONS /admin/stock` · [`admin/admin.go:22`](../../../../admin/admin.go#L22)
- REST `PATCH /admin/stock/{id}` · [`admin/admin.go:20`](../../../../admin/admin.go#L20)
- REST `PURGE /admin/cache` · [`admin/admin.go:26`](../../../../admin/admin.go#L26)
- REST `PUT /admin/stock` · [`admin/admin.go:19`](../../../../admin/admin.go#L19)
- REST `TRACE /admin/trace` · [`admin/admin.go:24`](../../../../admin/admin.go#L24)

## Uses

None.

## Used by

- [Go package `api`](api.md) · exact · Go import · [`api/router.go:9`](../../../../api/router.go#L9)

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__admin[["Go package admin · library"]]:::this
  go_module___Aroot__api[["Go package api · library"]]
  go_module___Aroot__api --> go_module___Aroot__admin
  classDef this stroke-width:3px
```
