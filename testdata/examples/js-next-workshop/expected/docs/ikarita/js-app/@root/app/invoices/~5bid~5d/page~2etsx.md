---
type: Part
title: "TypeScript file app/invoices/[id]/page.tsx"
description: "One invoice, with the button to pay it."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Next.js app `bike-workshop`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/invoices`](../../invoices.md) › [folder `app/invoices/[id]`](../~5bid~5d.md) › TypeScript file `app/invoices/[id]/page.tsx`

# TypeScript file `app/invoices/[id]/page.tsx`

- Kind: TypeScript file
- Code: [`app/invoices/[id]/page.tsx`](../../../../../../../app/invoices/%5Bid%5D/page.tsx)

## What it does

> One invoice, with the button to pay it.

## Entry points and pages

- Page `/invoices/[id]` · [`app/invoices/[id]/page.tsx`](../../../../../../../app/invoices/%5Bid%5D/page.tsx)

## Uses

- [TypeScript file `app/invoices/[id]/actions.ts`](actions~2ets.md) · exact · import, calls `payInvoice` · [`app/invoices/[id]/page.tsx:4`](../../../../../../../app/invoices/%5Bid%5D/page.tsx#L4)
- [folder `components`](../../../components.md) · exact · 1 relation of a part inside · [`app/invoices/[id]/page.tsx:2`](../../../../../../../app/invoices/%5Bid%5D/page.tsx#L2)
- [folder `db`](../../../db.md) · exact · 1 relation of a part inside · [`app/invoices/[id]/page.tsx:3`](../../../../../../../app/invoices/%5Bid%5D/page.tsx#L3)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__invoices___T5bid_T5d__actions_T2ets["TypeScript file actions.ts"]
  js_app___Aroot__app__invoices___T5bid_T5d__page_T2etsx["TypeScript file page.tsx"]:::this
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__app__invoices___T5bid_T5d__page_T2etsx --> js_app___Aroot__app__invoices___T5bid_T5d__actions_T2ets
  js_app___Aroot__app__invoices___T5bid_T5d__page_T2etsx --> js_app___Aroot__components
  js_app___Aroot__app__invoices___T5bid_T5d__page_T2etsx --> js_app___Aroot__db
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
