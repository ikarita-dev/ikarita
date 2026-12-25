---
type: Part
title: "TypeScript file app/repairs/[id]/actions.ts"
description: "Ends a repair, makes its invoice and tells the customer."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Next.js app `bike-workshop`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/repairs`](../../repairs.md) › [folder `app/repairs/[id]`](../~5bid~5d.md) › TypeScript file `app/repairs/[id]/actions.ts`

# TypeScript file `app/repairs/[id]/actions.ts`

- Kind: TypeScript file
- Code: [`app/repairs/[id]/actions.ts`](../../../../../../../app/repairs/%5Bid%5D/actions.ts)
- Runs in: `server`

## What it does

> Ends a repair, makes its invoice and tells the customer.

## Entry points and pages

None.

## Uses

- [folder `db`](../../../db.md) · exact · 2 relations of parts inside · [`app/repairs/[id]/actions.ts:5`](../../../../../../../app/repairs/%5Bid%5D/actions.ts#L5)
- [folder `lib`](../../../lib.md) · exact · 1 relation of a part inside · [`app/repairs/[id]/actions.ts:7`](../../../../../../../app/repairs/%5Bid%5D/actions.ts#L7)

## Used by

- [TypeScript file `app/repairs/[id]/page.tsx`](page~2etsx.md) · exact · import, calls `finishRepair` · [`app/repairs/[id]/page.tsx:4`](../../../../../../../app/repairs/%5Bid%5D/page.tsx#L4)

## Addresses to check

- `/repairs/[id]`

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__repairs___T5bid_T5d__actions_T2ets["TypeScript file actions.ts"]:::this
  js_app___Aroot__app__repairs___T5bid_T5d__page_T2etsx["TypeScript file page.tsx"]
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__app__repairs___T5bid_T5d__actions_T2ets --> js_app___Aroot__db
  js_app___Aroot__app__repairs___T5bid_T5d__actions_T2ets --> js_app___Aroot__lib
  js_app___Aroot__app__repairs___T5bid_T5d__page_T2etsx --> js_app___Aroot__app__repairs___T5bid_T5d__actions_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
