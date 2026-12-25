---
type: Part
title: "folder app/bikes"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `bike-workshop`](../../@root.md) › [folder `app`](../app.md) › folder `app/bikes`

# folder `app/bikes`

- Kind: folder
- Code: [`app/bikes/[id]/page.tsx`](../../../../../app/bikes/%5Bid%5D/page.tsx)

## What it does

No description yet.

## Entry points and pages

- Page `/bikes` · [TypeScript file `app/bikes/page.tsx`](bikes/page~2etsx.md) · [`app/bikes/page.tsx`](../../../../../app/bikes/page.tsx)
- Page `/bikes/[id]` · [TypeScript file `app/bikes/[id]/page.tsx`](bikes/~5bid~5d/page~2etsx.md) · [`app/bikes/[id]/page.tsx`](../../../../../app/bikes/%5Bid%5D/page.tsx)

## Uses

- [folder `components`](../components.md) · exact · 2 relations of parts inside · [`app/bikes/[id]/page.tsx:2`](../../../../../app/bikes/%5Bid%5D/page.tsx#L2)
- [folder `db`](../db.md) · exact · 2 relations of parts inside · [`app/bikes/[id]/page.tsx:3`](../../../../../app/bikes/%5Bid%5D/page.tsx#L3)

Indirect: 3 more parts, through the parts above.

## Used by

- [Proxy `proxy.ts`](../proxy~2ets.md) · exact · runs `/bikes/:path*` · [`proxy.ts:9`](../../../../../proxy.ts#L9)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__proxy_T2ets["Proxy proxy.ts"]:::outside
  js_app___Aroot__app__bikes["folder bikes"]:::this
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__proxy_T2ets --> js_app___Aroot__app__bikes
  js_app___Aroot__app__bikes --> js_app___Aroot__components
  js_app___Aroot__app__bikes --> js_app___Aroot__db
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  subgraph js_app___Aroot__app__bikes ["folder bikes"]
    js_app___Aroot__app__bikes__page_T2etsx["TypeScript file page.tsx"]
    js_app___Aroot__app__bikes___T5bid_T5d["folder [id]"]
  end
  js_app___Aroot__app__bikes__page_T2etsx --> js_app___Aroot__components
  js_app___Aroot__app__bikes__page_T2etsx --> js_app___Aroot__db
  js_app___Aroot__app__bikes___T5bid_T5d --> js_app___Aroot__components
  js_app___Aroot__app__bikes___T5bid_T5d --> js_app___Aroot__db
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/bikes/page.tsx`](bikes/page~2etsx.md) · All bikes, with a search. · uses 2, used by 0
- [folder `app/bikes/[id]`](bikes/~5bid~5d.md) · No description yet. · uses 2, used by 0
