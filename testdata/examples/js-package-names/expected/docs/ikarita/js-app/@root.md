---
type: Part
title: "Node.js program shop"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Node.js program `shop`

# Node.js program `shop`

- Kind: Node.js program
- Output: binary
- Code: [`package.json`](../../../package.json)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [library `packages/a`](packages-a.md) · exact · package dependency, and 2 relations of parts inside · [`package.json:3`](../../../package.json#L3)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot("Node.js program shop · binary"):::this
  js_app__packages_a("library packages/a · library")
  js_app___Aroot --> js_app__packages_a
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__packages_a("library packages/a · library"):::outside
  subgraph js_app___Aroot ["Node.js program shop · binary"]
    js_app___Aroot__src["folder src"]
  end
  js_app___Aroot__src --> js_app__packages_a
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `src`](@root/src.md) · No description in the code. · uses 1, used by 0
