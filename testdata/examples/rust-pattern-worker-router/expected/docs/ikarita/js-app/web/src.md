---
type: Part
title: "folder web/src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Vite website `web`](../web.md) › folder `web/src`

# folder `web/src`

- Kind: folder
- Code: [`web/src/app.ts`](../../../../web/src/app.ts)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [crate `items-worker`](../../crate/items-worker.md) · approximate · 1 relation of a part inside · [`web/src/app.ts:4`](../../../../web/src/app.ts#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__items_worker("crate items-worker · Worker"):::outside
  js_app__web__src["folder src"]:::this
  js_app__web__src -.-> crate__items_worker
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__items_worker("crate items-worker · Worker"):::outside
  subgraph js_app__web__src ["folder src"]
    js_app__web__src__app_T2ets["TypeScript file app.ts"]
  end
  js_app__web__src__app_T2ets -.-> crate__items_worker
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `web/src/app.ts`](src/app~2ets.md) · Shows the list of the items. · uses 1, used by 0
