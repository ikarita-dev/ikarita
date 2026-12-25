---
type: Part
title: "static folder web/static"
description: "Static folder: files `1 .css, 1 .js`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/workshop`](../@root.md) › static folder `web/static`

# static folder `web/static`

- Kind: static folder
- Code: [`web/static/`](../../../../web/static/)

## What it does

- Files: `1 .css, 1 .js`
- Served at: `/static`

## Entry points and pages

None.

## Uses

None.

## Used by

- [Go package `cmd/desk`](cmd-desk.md) · exact · serves `web/static` · [`cmd/desk/main.go:44`](../../../../cmd/desk/main.go#L44)

## Addresses to check

- `workshop.css`: `/tools`, `/…/kiosk/bookings`
- `workshop.js`: `/tools`, `/…/kiosk/bookings`

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_desk[["Go package cmd/desk · binary"]]
  go_module___Aroot__static["static folder static"]:::this
  go_module___Aroot__cmd_desk --> go_module___Aroot__static
  classDef this stroke-width:3px
```
