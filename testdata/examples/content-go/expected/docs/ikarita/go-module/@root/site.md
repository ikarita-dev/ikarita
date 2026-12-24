---
type: Part
title: "static folder web/site"
description: "Static folder: files `1 .css, 1 .html`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `bakery.dev/shop`](../@root.md) › static folder `web/site`

# static folder `web/site`

- Kind: static folder
- Code: [`web/site/`](../../../../web/site/)

## What it does

- Files: `1 .css, 1 .html`
- Folders: `css`
- Served at: `/`

## Entry points and pages

None.

## Uses

None.

## Used by

- [Go package `web`](web.md) · exact · serves `site` · [`web/web.go:9`](../../../../web/web.go#L9)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__web[["Go package web · library"]]
  go_module___Aroot__site["static folder site"]:::this
  go_module___Aroot__web --> go_module___Aroot__site
  classDef this stroke-width:3px
```
