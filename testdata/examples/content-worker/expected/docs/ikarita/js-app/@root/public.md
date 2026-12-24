---
type: Part
title: "static folder public"
description: "Static folder: files `1 .html, 1 .svg`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Worker `library`](../@root.md) › static folder `public`

# static folder `public`

- Kind: static folder
- Code: [`public/`](../../../../public/)

## What it does

- Files: `1 .html, 1 .svg`
- Folders: `images`
- Served at: `/`

## Entry points and pages

- Page `public/index.html` · [`public/index.html`](../../../../public/index.html)

## Uses

None.

## Used by

- [folder `src`](src.md) · exact · 1 relation of a part inside · [`wrangler.jsonc:4`](../../../../wrangler.jsonc#L4)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__src["folder src"]
  js_app___Aroot__public["static folder public"]:::this
  js_app___Aroot__src --> js_app___Aroot__public
  classDef this stroke-width:3px
```
