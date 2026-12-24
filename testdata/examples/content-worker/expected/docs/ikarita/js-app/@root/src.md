---
type: Part
title: "folder src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Worker `library`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/index.ts`](../../../../src/index.ts)

## What it does

No description yet.

## Entry points and pages

- Worker `fetch` · [TypeScript file `src/index.ts`](src/index~2ets.md) · [`src/index.ts:3`](../../../../src/index.ts#L3)

## Uses

- [static folder `public`](public.md) · exact · 1 relation of a part inside · [`wrangler.jsonc:4`](../../../../wrangler.jsonc#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__src["folder src"]:::this
  js_app___Aroot__public["static folder public"]
  js_app___Aroot__src --> js_app___Aroot__public
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot__public["static folder public"]:::outside
  subgraph js_app___Aroot__src ["folder src"]
    js_app___Aroot__src__index_T2ets["TypeScript file index.ts"]
  end
  js_app___Aroot__src__index_T2ets --> js_app___Aroot__public
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `src/index.ts`](src/index~2ets.md) · No description yet. · uses 1, used by 0
