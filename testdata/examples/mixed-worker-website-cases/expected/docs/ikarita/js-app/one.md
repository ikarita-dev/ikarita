---
type: Part
title: "Vite website one"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Vite website `one`

# Vite website `one`

- Kind: Vite website
- Output: website
- Code: [`one/package.json`](../../../one/package.json)
- Tags: `react`, `vite`

## What it does

No description in the code.

Not on the map: 1 configuration file.

## Entry points and pages

- Page `index.html` · [`one/index.html`](../../../one/index.html)

## Uses

None at this level.

## Used by

- [crate `api-one`](../crate/api-one.md) · exact · serves `dist` · [`one/wrangler.jsonc:3`](../../../one/wrangler.jsonc#L3)

## Neighbours

```mermaid
flowchart TB
  crate__api_one("crate api-one · Worker")
  js_app__one("Vite website one · website"):::this
  crate__api_one --> js_app__one
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph js_app__one ["Vite website one · website"]
    js_app__one__src["folder src"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `one/src`](one/src.md) · No description in the code. · uses 0, used by 0
