---
type: Part
title: "Vite website web"
description: "The website of the items."
x-ikarita-format: "1"
---

[Map](../README.md) › Vite website `web`

# Vite website `web`

- Kind: Vite website
- Code: [`web/package.json`](../../../web/package.json)
- Tags: `vite`

## What it does

The `description` in `package.json`: The website of the items.

The doc comment:

> Shows the list of the items.

Not on the map: 1 configuration file.

## Entry points and pages

- Page `index.html` · [`web/index.html`](../../../web/index.html)

## Uses

- [crate `items-worker`](../crate/items-worker.md) · approximate · 1 relation of a part inside · [`web/src/app.ts:4`](../../../web/src/app.ts#L4)

## Used by

- [crate `items-worker`](../crate/items-worker.md) · exact · serves `web/dist` · [`wrangler.toml:6`](../../../wrangler.toml#L6)

## Neighbours

```mermaid
flowchart TB
  crate__items_worker("crate items-worker · Worker")
  js_app__web("Vite website web"):::this
  crate__items_worker --> js_app__web
  js_app__web -.-> crate__items_worker
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__items_worker("crate items-worker · Worker"):::outside
  subgraph js_app__web ["Vite website web"]
    js_app__web__src["folder src"]
  end
  js_app__web__src -.-> crate__items_worker
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `web/src`](web/src.md) · No description in the code. · uses 1, used by 0
