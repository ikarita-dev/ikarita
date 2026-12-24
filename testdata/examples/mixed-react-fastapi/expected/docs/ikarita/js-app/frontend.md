---
type: Part
title: "website frontend"
description: "The pages of a market."
x-ikarita-format: "1"
---

[Map](../README.md) › website `frontend`

# website `frontend`

- Kind: website
- Code: [`frontend/package.json`](../../../frontend/package.json)
- Tags: `react`, `vite`

## What it does

The `description` in `package.json`: The pages of a market.

The doc comment:

> Starts the page of the market.

## Entry points and pages

- Page `index.html` · [`frontend/index.html`](../../../frontend/index.html)

## Uses

- [FastAPI app `backend`](../python-app/backend.md) · approximate · 2 relations of parts inside · [`frontend/src/cart.ts:3`](../../../frontend/src/cart.ts#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__frontend("website frontend"):::this
  python_app__backend("FastAPI app backend · website")
  js_app__frontend -.-> python_app__backend
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  python_app__backend("FastAPI app backend · website"):::outside
  subgraph js_app__frontend ["website frontend"]
    js_app__frontend__src["folder src"]
  end
  js_app__frontend__src -.-> python_app__backend
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `frontend/src`](frontend/src.md) · No description yet. · uses 1, used by 0
