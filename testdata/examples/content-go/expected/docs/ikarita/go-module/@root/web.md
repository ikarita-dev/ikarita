---
type: Part
title: "Go package web"
description: "Package web holds the files of the website."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `bakery.dev/shop`](../@root.md) › Go package `web`

# Go package `web`

- Kind: Go package
- Output: library
- Code: [`web/web.go`](../../../../web/web.go)

## What it does

> Package web holds the files of the website.

## Entry points and pages

None.

## Uses

- [static folder `web/site`](site.md) · exact · serves `site` · [`web/web.go:9`](../../../../web/web.go#L9)

## Used by

- [Go package `cmd/shop`](cmd-shop.md) · exact · Go import · [`cmd/shop/main.go:9`](../../../../cmd/shop/main.go#L9)

## Addresses to check

- `web.go`: `/`

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_shop[["Go package cmd/shop · binary"]]
  go_module___Aroot__web[["Go package web · library"]]:::this
  go_module___Aroot__site["static folder site"]
  go_module___Aroot__cmd_shop --> go_module___Aroot__web
  go_module___Aroot__web --> go_module___Aroot__site
  classDef this stroke-width:3px
```
