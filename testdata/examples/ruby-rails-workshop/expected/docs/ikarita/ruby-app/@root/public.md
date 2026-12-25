---
type: Part
title: "static folder public"
description: "Static folder: files `2 .html, 1 .svg`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `.`](../@root.md) › static folder `public`

# static folder `public`

- Kind: static folder
- Code: [`public/`](../../../../public/)

## What it does

- Files: `2 .html, 1 .svg`
- Served at: `/`

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `app`](app.md) · exact · 1 relation of a part inside · [`app/views/layouts/application.html.erb:8`](../../../../app/views/layouts/application.html.erb#L8)

Indirect: 2 more parts, through the parts above.

## Addresses to check

- `icon.svg`: More than 16 routes

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app["folder app"]
  ruby_app___Aroot__public["static folder public"]:::this
  ruby_app___Aroot__app --> ruby_app___Aroot__public
  classDef this stroke-width:3px
```
