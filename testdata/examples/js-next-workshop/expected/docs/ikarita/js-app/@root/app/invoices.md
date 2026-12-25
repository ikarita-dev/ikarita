---
type: Part
title: "folder app/invoices"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `bike-workshop`](../../@root.md) › [folder `app`](../app.md) › folder `app/invoices`

# folder `app/invoices`

- Kind: folder
- Code: [`app/invoices/[id]/actions.ts`](../../../../../app/invoices/%5Bid%5D/actions.ts)

## What it does

No description yet.

## Entry points and pages

- Page `/invoices/[id]` · [TypeScript file `app/invoices/[id]/page.tsx`](invoices/~5bid~5d/page~2etsx.md) · [`app/invoices/[id]/page.tsx`](../../../../../app/invoices/%5Bid%5D/page.tsx)

## Uses

- [folder `components`](../components.md) · exact · 1 relation of a part inside · [`app/invoices/[id]/page.tsx:2`](../../../../../app/invoices/%5Bid%5D/page.tsx#L2)
- [folder `db`](../db.md) · exact · 2 relations of parts inside · [`app/invoices/[id]/actions.ts:5`](../../../../../app/invoices/%5Bid%5D/actions.ts#L5)
- [folder `lib`](../lib.md) · exact · 1 relation of a part inside · [`app/invoices/[id]/actions.ts:6`](../../../../../app/invoices/%5Bid%5D/actions.ts#L6)

Indirect: 2 more parts, through the parts above.

## Used by

- [Proxy `proxy.ts`](../proxy~2ets.md) · exact · runs `/invoices/:path*` · [`proxy.ts:9`](../../../../../proxy.ts#L9)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__proxy_T2ets["Proxy proxy.ts"]:::outside
  js_app___Aroot__app__invoices["folder invoices"]:::this
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__proxy_T2ets --> js_app___Aroot__app__invoices
  js_app___Aroot__app__invoices --> js_app___Aroot__components
  js_app___Aroot__app__invoices --> js_app___Aroot__db
  js_app___Aroot__app__invoices --> js_app___Aroot__lib
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__lib["folder lib"]:::outside
  subgraph js_app___Aroot__app__invoices ["folder invoices"]
    js_app___Aroot__app__invoices___T5bid_T5d["folder [id]"]
  end
  js_app___Aroot__app__invoices___T5bid_T5d --> js_app___Aroot__components
  js_app___Aroot__app__invoices___T5bid_T5d --> js_app___Aroot__db
  js_app___Aroot__app__invoices___T5bid_T5d --> js_app___Aroot__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app/invoices/[id]`](invoices/~5bid~5d.md) · No description yet. · uses 3, used by 0
