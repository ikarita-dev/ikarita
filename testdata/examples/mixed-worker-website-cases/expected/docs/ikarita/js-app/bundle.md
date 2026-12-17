---
type: Part
title: "Vite website bundle"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Vite website `bundle`

# Vite website `bundle`

- Kind: Vite website
- Output: website
- Code: [`bundle/package.json`](../../../bundle/package.json)

## What it does

No description in the code.

Not on the map: 1 configuration file.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [crate `bundle-worker`](../crate/bundle-worker.md) · exact · serves `dist` · [`bundle/wrangler.jsonc:3`](../../../bundle/wrangler.jsonc#L3)

## Neighbours

```mermaid
flowchart TB
  crate__bundle_worker("crate bundle-worker · Worker")
  js_app__bundle("Vite website bundle · website"):::this
  crate__bundle_worker --> js_app__bundle
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph js_app__bundle ["Vite website bundle · website"]
    js_app__bundle__src["folder src"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `bundle/src`](bundle/src.md) · No description in the code. · uses 0, used by 0
