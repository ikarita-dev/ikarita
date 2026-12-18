---
type: Part
title: "folder combo/src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Worker `combo`](../combo.md) › folder `combo/src`

# folder `combo/src`

- Kind: folder
- Code: [`combo/src/app.ts`](../../../../combo/src/app.ts)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [folder `combo/worker`](worker.md) · approximate · 1 relation of a part inside · [`combo/src/app.ts:1`](../../../../combo/src/app.ts#L1)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__combo__src["folder src"]:::this
  js_app__combo__worker["folder worker"]
  js_app__combo__src -.-> js_app__combo__worker
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__combo__worker["folder worker"]:::outside
  subgraph js_app__combo__src ["folder src"]
    js_app__combo__src__app_T2ets["TypeScript file app.ts"]
  end
  js_app__combo__src__app_T2ets -.-> js_app__combo__worker
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `combo/src/app.ts`](src/app~2ets.md) · No description in the code. · uses 1, used by 0
