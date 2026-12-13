---
type: Part
title: "Go package web"
description: "Package web answers the requests of the browser."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/tagged`](../@root.md) › Go package `web`

# Go package `web`

- Kind: Go package
- Output: library
- Code: [`web/web.go`](../../../../web/web.go)
- Tags: `chi`, `echo`, `fiber`, `gin`, `gorilla/mux`, `httprouter`

## What it does

> Package web answers the requests of the browser.

## Entry points and pages

None.

## Uses

- [Go package `helpers`](helpers.md) · exact · Go import · [`web/web.go:12`](../../../../web/web.go#L12)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__helpers[["Go package helpers · library"]]
  go_module___Aroot__web[["Go package web · library"]]:::this
  go_module___Aroot__web --> go_module___Aroot__helpers
  classDef this stroke-width:3px
```
