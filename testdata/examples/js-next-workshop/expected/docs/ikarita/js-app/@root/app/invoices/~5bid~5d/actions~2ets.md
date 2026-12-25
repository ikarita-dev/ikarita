---
type: Part
title: "TypeScript file app/invoices/[id]/actions.ts"
description: "Opens the payment page for an invoice."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Next.js app `bike-workshop`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/invoices`](../../invoices.md) › [folder `app/invoices/[id]`](../~5bid~5d.md) › TypeScript file `app/invoices/[id]/actions.ts`

# TypeScript file `app/invoices/[id]/actions.ts`

- Kind: TypeScript file
- Code: [`app/invoices/[id]/actions.ts`](../../../../../../../app/invoices/%5Bid%5D/actions.ts)
- Runs in: `server`

## What it does

> Opens the payment page for an invoice.

## Entry points and pages

None.

## Uses

- [folder `db`](../../../db.md) · exact · 1 relation of a part inside · [`app/invoices/[id]/actions.ts:5`](../../../../../../../app/invoices/%5Bid%5D/actions.ts#L5)
- [folder `lib`](../../../lib.md) · exact · 1 relation of a part inside · [`app/invoices/[id]/actions.ts:6`](../../../../../../../app/invoices/%5Bid%5D/actions.ts#L6)

## Used by

- [TypeScript file `app/invoices/[id]/page.tsx`](page~2etsx.md) · exact · import, calls `payInvoice` · [`app/invoices/[id]/page.tsx:4`](../../../../../../../app/invoices/%5Bid%5D/page.tsx#L4)

## Addresses to check

- `/invoices/[id]`

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__invoices___T5bid_T5d__actions_T2ets["TypeScript file actions.ts"]:::this
  js_app___Aroot__app__invoices___T5bid_T5d__page_T2etsx["TypeScript file page.tsx"]
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__app__invoices___T5bid_T5d__actions_T2ets --> js_app___Aroot__db
  js_app___Aroot__app__invoices___T5bid_T5d__actions_T2ets --> js_app___Aroot__lib
  js_app___Aroot__app__invoices___T5bid_T5d__page_T2etsx --> js_app___Aroot__app__invoices___T5bid_T5d__actions_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
