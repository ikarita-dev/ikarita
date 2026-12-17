---
type: Part
title: "folder src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Node.js program `shop`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/db.ts`](../../../../src/db.ts)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [library `packages/a`](../packages-a.md) · exact · 2 relations of parts inside · [`src/main.ts:2`](../../../../src/main.ts#L2)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  js_app__packages_a("library packages/a · library"):::outside
  js_app___Aroot__src["folder src"]:::this
  js_app___Aroot__src --> js_app__packages_a
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This level has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  js_app__packages_a("library packages/a · library"):::outside
  subgraph js_app___Aroot__src ["folder src"]
    js_app___Aroot__src__db_T2ets["TypeScript file db.ts"]
    js_app___Aroot__src__main_T2ets["TypeScript file main.ts"]
  end
  js_app___Aroot__src__main_T2ets --> js_app__packages_a
  js_app___Aroot__src__main_T2ets --> js_app___Aroot__src__db_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `src/main.ts`](src/main~2ets.md) · No description in the code. · uses 2, used by 0

### Row 2

- [TypeScript file `src/db.ts`](src/db~2ets.md) · No description in the code. · uses 0, used by 1
