---
type: Part
title: "library packages/money"
description: "Shows an amount in euros."
x-ikarita-format: "1"
---

[Map](../README.md) › library `packages/money`

# library `packages/money`

- Kind: library
- Code: [`packages/money/package.json`](../../../packages/money/package.json)

## What it does

The `description` in `package.json`: Shows an amount in euros.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Next.js app `bike-desk`](@root.md) · exact · package dependency, and 1 relation of a part inside · [`package.json:7`](../../../package.json#L7)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot("Next.js app bike-desk · website")
  js_app__packages_money("library packages/money"):::this
  js_app___Aroot --> js_app__packages_money
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot("Next.js app bike-desk · website"):::outside
  subgraph js_app__packages_money ["library packages/money"]
    js_app__packages_money__src["folder src"]
  end
  js_app___Aroot --> js_app__packages_money__src
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `packages/money/src`](packages-money/src.md) · No description yet. · uses 0, used by 1
