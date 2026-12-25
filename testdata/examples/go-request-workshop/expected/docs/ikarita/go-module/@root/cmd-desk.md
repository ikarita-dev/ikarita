---
type: Part
title: "Go package cmd/desk"
description: "The desk is the website of the workshop."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/workshop`](../@root.md) › Go package `cmd/desk`

# Go package `cmd/desk`

- Kind: Go package
- Output: binary
- Code: [`cmd/desk/main.go`](../../../../cmd/desk/main.go)
- Tags: `chi`

## What it does

> The desk is the website of the workshop.

## Entry points and pages

- REST `ANY /static/*` · [`cmd/desk/main.go:44`](../../../../cmd/desk/main.go#L44)
- REST `GET /` · [`cmd/desk/main.go:34`](../../../../cmd/desk/main.go#L34)
- REST `GET /admin` · [`cmd/desk/admin.go:20`](../../../../cmd/desk/admin.go#L20)
- REST `GET /admin/export/{table}` · [`cmd/desk/admin.go:21`](../../../../cmd/desk/admin.go#L21)
- REST `GET /loans/members/{id}` · [`cmd/desk/tools.go:47`](../../../../cmd/desk/tools.go#L47)
- REST `GET /tools` · [`cmd/desk/main.go:37`](../../../../cmd/desk/main.go#L37)
- REST `POST /loans` · [`cmd/desk/main.go:40`](../../../../cmd/desk/main.go#L40)
- REST `POST /tools/{id}` · [`cmd/desk/main.go:38`](../../../../cmd/desk/main.go#L38)

## Uses

- [Go package `internal/pages`](internal-pages.md) · exact · Go import · [`cmd/desk/main.go:11`](../../../../cmd/desk/main.go#L11)
- [Go package `internal/paths`](internal-paths.md) · exact · Go import · [`cmd/desk/main.go:12`](../../../../cmd/desk/main.go#L12)
- [Go package `internal/stock`](internal-stock.md) · exact · Go import · [`cmd/desk/main.go:13`](../../../../cmd/desk/main.go#L13)
- [Go package `internal/store`](internal-store.md) · exact · Go import · [`cmd/desk/main.go:14`](../../../../cmd/desk/main.go#L14)
- [Go package `internal/views`](internal-views.md) · exact · Go import · [`cmd/desk/tools.go:9`](../../../../cmd/desk/tools.go#L9)
- [static folder `web/static`](static.md) · exact · serves `web/static` · [`cmd/desk/main.go:44`](../../../../cmd/desk/main.go#L44)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Addresses to check

- `main.go`: `/`, `/admin`, `/admin/export/{table}`, `/loans`, `/loans/members/{id}`, `/static/*`, `/tools`, `/tools/{id}`
- `tools.go`: `/loans`, `/loans/members/{id}`, `/tools`, `/tools/{id}`

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
