---
type: Part
title: "folder combo/worker"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Worker `combo`](../combo.md) › folder `combo/worker`

# folder `combo/worker`

- Kind: folder
- Code: [`combo/worker/index.ts`](../../../../combo/worker/index.ts)

## What it does

No description in the code.

## Entry points and pages

- Worker `fetch` · [TypeScript file `combo/worker/index.ts`](worker/index~2ets.md) · [`combo/worker/index.ts:2`](../../../../combo/worker/index.ts#L2)

## Uses

None.

## Used by

- [folder `combo/src`](src.md) · approximate · 1 relation of a part inside · [`combo/src/app.ts:1`](../../../../combo/src/app.ts#L1)

## Neighbours

```mermaid
flowchart TB
  js_app__combo__src["folder src"]
  js_app__combo__worker["folder worker"]:::this
  js_app__combo__src -.-> js_app__combo__worker
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__combo__src["folder src"]:::outside
  subgraph js_app__combo__worker ["folder worker"]
    js_app__combo__worker__index_T2ets["TypeScript file index.ts"]
  end
  js_app__combo__src -.-> js_app__combo__worker__index_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `combo/worker/index.ts`](worker/index~2ets.md) · No description in the code. · uses 0, used by 1
