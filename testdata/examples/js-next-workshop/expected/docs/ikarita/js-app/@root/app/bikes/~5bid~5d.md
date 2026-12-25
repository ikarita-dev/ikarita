---
type: Part
title: "folder app/bikes/[id]"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Next.js app `bike-workshop`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/bikes`](../bikes.md) › folder `app/bikes/[id]`

# folder `app/bikes/[id]`

- Kind: folder
- Code: [`app/bikes/[id]/page.tsx`](../../../../../../app/bikes/%5Bid%5D/page.tsx)

## What it does

No description yet.

## Entry points and pages

- Page `/bikes/[id]` · [TypeScript file `app/bikes/[id]/page.tsx`](~5bid~5d/page~2etsx.md) · [`app/bikes/[id]/page.tsx`](../../../../../../app/bikes/%5Bid%5D/page.tsx)

## Uses

- [folder `components`](../../components.md) · exact · 1 relation of a part inside · [`app/bikes/[id]/page.tsx:2`](../../../../../../app/bikes/%5Bid%5D/page.tsx#L2)
- [folder `db`](../../db.md) · exact · 1 relation of a part inside · [`app/bikes/[id]/page.tsx:3`](../../../../../../app/bikes/%5Bid%5D/page.tsx#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__bikes___T5bid_T5d["folder [id]"]:::this
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__app__bikes___T5bid_T5d --> js_app___Aroot__components
  js_app___Aroot__app__bikes___T5bid_T5d --> js_app___Aroot__db
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  subgraph js_app___Aroot__app__bikes___T5bid_T5d ["folder [id]"]
    js_app___Aroot__app__bikes___T5bid_T5d__page_T2etsx["TypeScript file page.tsx"]
  end
  js_app___Aroot__app__bikes___T5bid_T5d__page_T2etsx --> js_app___Aroot__components
  js_app___Aroot__app__bikes___T5bid_T5d__page_T2etsx --> js_app___Aroot__db
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/bikes/[id]/page.tsx`](~5bid~5d/page~2etsx.md) · One bike with its repairs. · uses 2, used by 0
