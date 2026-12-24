---
type: Part
title: "static folder own/public"
description: "Static folder: files `1 .css`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Worker `own`](../own.md) › static folder `own/public`

# static folder `own/public`

- Kind: static folder
- Code: [`own/public/`](../../../../own/public/)

## What it does

- Files: `1 .css`
- Served at: `/`

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `own/src`](src.md) · exact · 1 relation of a part inside · [`own/wrangler.jsonc:3`](../../../../own/wrangler.jsonc#L3)

## Neighbours

```mermaid
flowchart TB
  js_app__own__src["folder src"]
  js_app__own__public["static folder public"]:::this
  js_app__own__src --> js_app__own__public
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph js_app__own__public ["static folder public"]
    js_app__own__public__app_T2ejs["JavaScript file app.js"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `own/public/app.js`](public/app~2ejs.md) · No description yet. · uses 0, used by 0
