---
type: Part
title: "folder app/customers"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `bike-workshop`](../../@root.md) › [folder `app`](../app.md) › folder `app/customers`

# folder `app/customers`

- Kind: folder
- Code: [`app/customers/[id]/page.tsx`](../../../../../app/customers/%5Bid%5D/page.tsx)

## What it does

No description yet.

## Entry points and pages

- Page `/customers` · [TypeScript file `app/customers/page.tsx`](customers/page~2etsx.md) · [`app/customers/page.tsx`](../../../../../app/customers/page.tsx)
- Page `/customers/[id]` · [TypeScript file `app/customers/[id]/page.tsx`](customers/~5bid~5d/page~2etsx.md) · [`app/customers/[id]/page.tsx`](../../../../../app/customers/%5Bid%5D/page.tsx)

## Uses

- [folder `db`](../db.md) · exact · 2 relations of parts inside · [`app/customers/[id]/page.tsx:2`](../../../../../app/customers/%5Bid%5D/page.tsx#L2)

## Used by

- [Proxy `proxy.ts`](../proxy~2ets.md) · exact · runs `/customers/:path*` · [`proxy.ts:9`](../../../../../proxy.ts#L9)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__proxy_T2ets["Proxy proxy.ts"]:::outside
  js_app___Aroot__app__customers["folder customers"]:::this
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__proxy_T2ets --> js_app___Aroot__app__customers
  js_app___Aroot__app__customers --> js_app___Aroot__db
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  js_app___Aroot__db["folder db"]:::outside
  subgraph js_app___Aroot__app__customers ["folder customers"]
    js_app___Aroot__app__customers__page_T2etsx["TypeScript file page.tsx"]
    js_app___Aroot__app__customers___T5bid_T5d["folder [id]"]
  end
  js_app___Aroot__app__customers__page_T2etsx --> js_app___Aroot__db
  js_app___Aroot__app__customers___T5bid_T5d --> js_app___Aroot__db
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/customers/page.tsx`](customers/page~2etsx.md) · The customers, by name. · uses 1, used by 0
- [folder `app/customers/[id]`](customers/~5bid~5d.md) · No description yet. · uses 1, used by 0
