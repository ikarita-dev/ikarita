---
type: Part
title: "folder app/repairs/[id]"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Next.js app `bike-workshop`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/repairs`](../repairs.md) › folder `app/repairs/[id]`

# folder `app/repairs/[id]`

- Kind: folder
- Code: [`app/repairs/[id]/actions.ts`](../../../../../../app/repairs/%5Bid%5D/actions.ts)

## What it does

No description yet.

## Entry points and pages

- Page `/repairs/[id]` · [TypeScript file `app/repairs/[id]/page.tsx`](~5bid~5d/page~2etsx.md) · [`app/repairs/[id]/page.tsx`](../../../../../../app/repairs/%5Bid%5D/page.tsx)

## Uses

- [folder `components`](../../components.md) · exact · 1 relation of a part inside · [`app/repairs/[id]/page.tsx:2`](../../../../../../app/repairs/%5Bid%5D/page.tsx#L2)
- [folder `db`](../../db.md) · exact · 3 relations of parts inside · [`app/repairs/[id]/actions.ts:5`](../../../../../../app/repairs/%5Bid%5D/actions.ts#L5)
- [folder `lib`](../../lib.md) · exact · 1 relation of a part inside · [`app/repairs/[id]/actions.ts:7`](../../../../../../app/repairs/%5Bid%5D/actions.ts#L7)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__repairs___T5bid_T5d["folder [id]"]:::this
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__app__repairs___T5bid_T5d --> js_app___Aroot__components
  js_app___Aroot__app__repairs___T5bid_T5d --> js_app___Aroot__db
  js_app___Aroot__app__repairs___T5bid_T5d --> js_app___Aroot__lib
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 3 related parts outside and 5 relations.

```mermaid
flowchart TB
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__lib["folder lib"]:::outside
  subgraph js_app___Aroot__app__repairs___T5bid_T5d ["folder [id]"]
    js_app___Aroot__app__repairs___T5bid_T5d__actions_T2ets["TypeScript file actions.ts"]
    js_app___Aroot__app__repairs___T5bid_T5d__page_T2etsx["TypeScript file page.tsx"]
  end
  js_app___Aroot__app__repairs___T5bid_T5d__actions_T2ets --> js_app___Aroot__db
  js_app___Aroot__app__repairs___T5bid_T5d__actions_T2ets --> js_app___Aroot__lib
  js_app___Aroot__app__repairs___T5bid_T5d__page_T2etsx --> js_app___Aroot__app__repairs___T5bid_T5d__actions_T2ets
  js_app___Aroot__app__repairs___T5bid_T5d__page_T2etsx --> js_app___Aroot__components
  js_app___Aroot__app__repairs___T5bid_T5d__page_T2etsx --> js_app___Aroot__db
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/repairs/[id]/page.tsx`](~5bid~5d/page~2etsx.md) · One repair with its state. · uses 3, used by 0

### Row 2

- [TypeScript file `app/repairs/[id]/actions.ts`](~5bid~5d/actions~2ets.md) · Ends a repair, makes its invoice and tells the customer. · uses 2, used by 1
