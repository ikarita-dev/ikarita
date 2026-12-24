---
type: Part
title: "Vite website frontend"
description: "Starts the pages of the desk."
x-ikarita-format: "1"
---

[Map](../README.md) › Vite website `frontend`

# Vite website `frontend`

- Kind: Vite website
- Code: [`frontend/package.json`](../../../frontend/package.json)
- Tags: `react`, `vite`

## What it does

> Starts the pages of the desk.

Not on the map: 1 configuration file.

## Entry points and pages

- Page `index.html` · [`frontend/index.html`](../../../frontend/index.html)

## Uses

- [FastAPI app `backend`](../python-app/backend.md) · approximate · 1 relation of a part inside · [`frontend/src/tickets.ts:2`](../../../frontend/src/tickets.ts#L2)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__frontend("Vite website frontend"):::this
  python_app__backend("FastAPI app backend · website")
  js_app__frontend -.-> python_app__backend
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  python_app__backend("FastAPI app backend · website"):::outside
  subgraph js_app__frontend ["Vite website frontend"]
    js_app__frontend__src["folder src"]
  end
  js_app__frontend__src -.-> python_app__backend
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `frontend/src`](frontend/src.md) · No description yet. · uses 1, used by 0
