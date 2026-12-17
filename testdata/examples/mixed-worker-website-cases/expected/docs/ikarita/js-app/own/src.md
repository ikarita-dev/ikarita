---
type: Part
title: "folder own/src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Worker `own`](../own.md) › folder `own/src`

# folder `own/src`

- Kind: folder
- Code: [`own/src/index.ts`](../../../../own/src/index.ts)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [folder `own/public`](public.md) · exact · 1 relation of a part inside · [`own/wrangler.jsonc:3`](../../../../own/wrangler.jsonc#L3)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  js_app__own__public["folder public"]
  js_app__own__src["folder src"]:::this
  js_app__own__src --> js_app__own__public
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__own__public["folder public"]:::outside
  subgraph js_app__own__src ["folder src"]
    js_app__own__src__index_T2ets["TypeScript file index.ts"]
  end
  js_app__own__src__index_T2ets --> js_app__own__public
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `own/src/index.ts`](src/index~2ets.md) · No description in the code. · uses 1, used by 0
