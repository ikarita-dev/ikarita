---
type: Part
title: "Vite website web"
description: "The shop website."
x-ikarita-format: "1"
---

[Map](../README.md) › Vite website `web`

# Vite website `web`

- Kind: Vite website
- Code: [`web/package.json`](../../../web/package.json)
- Tags: `vite`

## What it does

The `description` in `package.json`: The shop website.

Not on the map: 1 configuration file.

## Entry points and pages

- Page `index.html` · [`web/index.html`](../../../web/index.html)

## Uses

- [Worker `worker`](worker.md) · approximate · 2 relations of parts inside · [`web/src/forecast.ts:2`](../../../web/src/forecast.ts#L2)

## Used by

- [Worker `worker`](worker.md) · exact · 1 relation of a part inside · [`worker/wrangler.jsonc:4`](../../../worker/wrangler.jsonc#L4)

## Neighbours

```mermaid
flowchart TB
  js_app__web("Vite website web"):::this
  js_app__worker("Worker worker")
  js_app__web -.-> js_app__worker
  js_app__worker --> js_app__web
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__worker("Worker worker"):::outside
  subgraph js_app__web ["Vite website web"]
    js_app__web__src["folder src"]
  end
  js_app__web__src -.-> js_app__worker
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `web/src`](web/src.md) · No description in the code. · uses 1, used by 0
