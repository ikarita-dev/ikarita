---
type: Part
title: "folder src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Node.js program `shop`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/build/plan.ts`](../../../../src/build/plan.ts)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [folder `scripts`](scripts.md) · exact · 1 relation of a part inside · [`src/main.ts:2`](../../../../src/main.ts#L2)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__scripts["folder scripts"]
  js_app___Aroot__src["folder src"]:::this
  js_app___Aroot__src --> js_app___Aroot__scripts
  classDef this stroke-width:3px
```

## Inside

This level has 4 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  js_app___Aroot__scripts["folder scripts"]:::outside
  subgraph js_app___Aroot__src ["folder src"]
    js_app___Aroot__src__main_T2ets["TypeScript file main.ts"]
    js_app___Aroot__src__routes_T2egen_T2ets["TypeScript file routes.gen.ts"]
    js_app___Aroot__src__build["folder build"]
    js_app___Aroot__src__scripts["folder scripts"]
  end
  js_app___Aroot__src__main_T2ets --> js_app___Aroot__src__routes_T2egen_T2ets
  js_app___Aroot__src__main_T2ets --> js_app___Aroot__scripts
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `src/main.ts`](src/main~2ets.md) · No description in the code. · uses 2, used by 0
- [folder `src/build`](src/build.md) · No description in the code. · uses 0, used by 0
- [folder `src/scripts`](src/scripts.md) · No description in the code. · uses 0, used by 0

### Row 2

- [TypeScript file `src/routes.gen.ts`](src/routes~2egen~2ets.md) · No description in the code. · uses 0, used by 1
