---
type: Part
title: "library packages/a"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › library `packages/a`

# library `packages/a`

- Kind: library
- Output: library
- Code: [`packages/a/package.json`](../../../packages/a/package.json)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [Node.js program `shop`](@root.md) · exact · package dependency, and 2 relations of parts inside · [`package.json:3`](../../../package.json#L3)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot("Node.js program shop · binary")
  js_app__packages_a("library packages/a · library"):::this
  js_app___Aroot --> js_app__packages_a
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot("Node.js program shop · binary"):::outside
  subgraph js_app__packages_a ["library packages/a · library"]
    js_app__packages_a__lib["folder lib"]
  end
  js_app___Aroot --> js_app__packages_a__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `packages/a/lib`](packages-a/lib.md) · No description in the code. · uses 0, used by 1
