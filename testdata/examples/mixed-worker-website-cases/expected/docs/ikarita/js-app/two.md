---
type: Part
title: "Vite website two"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Vite website `two`

# Vite website `two`

- Kind: Vite website
- Output: website
- Code: [`two/package.json`](../../../two/package.json)
- Tags: `react`, `vite`

## What it does

No description in the code.

Not on the map: 1 configuration file.

## Entry points and pages

- Page `index.html` · [`two/index.html`](../../../two/index.html)

## Uses

None at this level.

## Used by

- [crate `api-two`](../crate/api-two.md) · approximate · serves `dist` · [`two/wrangler.jsonc:3`](../../../two/wrangler.jsonc#L3)

## Neighbours

```mermaid
flowchart TB
  crate__api_two("crate api-two · Worker")
  js_app__two("Vite website two · website"):::this
  crate__api_two -.-> js_app__two
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph js_app__two ["Vite website two · website"]
    js_app__two__src["folder src"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `two/src`](two/src.md) · No description in the code. · uses 0, used by 0
