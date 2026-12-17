---
type: Part
title: "Vite website web"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Vite website `web`

# Vite website `web`

- Kind: Vite website
- Output: website
- Code: [`web/package.json`](../../../web/package.json)
- Tags: `react`, `vite`

## What it does

No description in the code.

Not on the map: 1 configuration file.

## Entry points and pages

- Page `index.html` · [`web/index.html`](../../../web/index.html)

## Uses

None at this level.

## Used by

- [crate `shop-worker`](../crate/shop-worker.md) · exact · serves `web/dist` · [`wrangler.jsonc:5`](../../../wrangler.jsonc#L5)

## Neighbours

```mermaid
flowchart TB
  crate__shop_worker("crate shop-worker · Worker")
  js_app__web("Vite website web · website"):::this
  crate__shop_worker --> js_app__web
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph js_app__web ["Vite website web · website"]
    js_app__web__src["folder src"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `web/src`](web/src.md) · No description in the code. · uses 0, used by 0
