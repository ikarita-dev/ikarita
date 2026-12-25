---
type: Part
title: "TypeScript file app/repairs/[id]/page.tsx"
description: "One repair with its state."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Next.js app `bike-workshop`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/repairs`](../../repairs.md) › [folder `app/repairs/[id]`](../~5bid~5d.md) › TypeScript file `app/repairs/[id]/page.tsx`

# TypeScript file `app/repairs/[id]/page.tsx`

- Kind: TypeScript file
- Code: [`app/repairs/[id]/page.tsx`](../../../../../../../app/repairs/%5Bid%5D/page.tsx)

## What it does

> One repair with its state.

## Entry points and pages

- Page `/repairs/[id]` · [`app/repairs/[id]/page.tsx`](../../../../../../../app/repairs/%5Bid%5D/page.tsx)

## Uses

- [TypeScript file `app/repairs/[id]/actions.ts`](actions~2ets.md) · exact · import, calls `finishRepair` · [`app/repairs/[id]/page.tsx:4`](../../../../../../../app/repairs/%5Bid%5D/page.tsx#L4)
- [folder `components`](../../../components.md) · exact · 1 relation of a part inside · [`app/repairs/[id]/page.tsx:2`](../../../../../../../app/repairs/%5Bid%5D/page.tsx#L2)
- [folder `db`](../../../db.md) · exact · 1 relation of a part inside · [`app/repairs/[id]/page.tsx:3`](../../../../../../../app/repairs/%5Bid%5D/page.tsx#L3)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__repairs___T5bid_T5d__actions_T2ets["TypeScript file actions.ts"]
  js_app___Aroot__app__repairs___T5bid_T5d__page_T2etsx["TypeScript file page.tsx"]:::this
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__app__repairs___T5bid_T5d__page_T2etsx --> js_app___Aroot__app__repairs___T5bid_T5d__actions_T2ets
  js_app___Aroot__app__repairs___T5bid_T5d__page_T2etsx --> js_app___Aroot__components
  js_app___Aroot__app__repairs___T5bid_T5d__page_T2etsx --> js_app___Aroot__db
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
