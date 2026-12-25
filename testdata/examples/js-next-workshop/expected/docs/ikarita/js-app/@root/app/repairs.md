---
type: Part
title: "folder app/repairs"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `bike-workshop`](../../@root.md) › [folder `app`](../app.md) › folder `app/repairs`

# folder `app/repairs`

- Kind: folder
- Code: [`app/repairs/[id]/actions.ts`](../../../../../app/repairs/%5Bid%5D/actions.ts)

## What it does

No description yet.

## Entry points and pages

- Page `/repairs` · [TypeScript file `app/repairs/page.tsx`](repairs/page~2etsx.md) · [`app/repairs/page.tsx`](../../../../../app/repairs/page.tsx)
- Page `/repairs/[id]` · [TypeScript file `app/repairs/[id]/page.tsx`](repairs/~5bid~5d/page~2etsx.md) · [`app/repairs/[id]/page.tsx`](../../../../../app/repairs/%5Bid%5D/page.tsx)
- Page `/repairs/new` · [TypeScript file `app/repairs/new/page.tsx`](repairs/new/page~2etsx.md) · [`app/repairs/new/page.tsx`](../../../../../app/repairs/new/page.tsx)

## Uses

- [folder `components`](../components.md) · exact · 3 relations of parts inside · [`app/repairs/[id]/page.tsx:2`](../../../../../app/repairs/%5Bid%5D/page.tsx#L2)
- [folder `db`](../db.md) · exact · 6 relations of parts inside · [`app/repairs/[id]/actions.ts:5`](../../../../../app/repairs/%5Bid%5D/actions.ts#L5)
- [folder `lib`](../lib.md) · exact · 1 relation of a part inside · [`app/repairs/[id]/actions.ts:7`](../../../../../app/repairs/%5Bid%5D/actions.ts#L7)

Indirect: 1 more part, through the parts above.

## Used by

- [Proxy `proxy.ts`](../proxy~2ets.md) · exact · runs `/repairs/:path*` · [`proxy.ts:9`](../../../../../proxy.ts#L9)
- [folder `components`](../components.md) · approximate · 1 relation of a part inside · [`app/repairs/new/page.tsx:7`](../../../../../app/repairs/new/page.tsx#L7)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__proxy_T2ets["Proxy proxy.ts"]:::outside
  js_app___Aroot__app__repairs["folder repairs"]:::this
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__proxy_T2ets --> js_app___Aroot__app__repairs
  js_app___Aroot__app__repairs --> js_app___Aroot__components
  js_app___Aroot__app__repairs --> js_app___Aroot__db
  js_app___Aroot__app__repairs --> js_app___Aroot__lib
  js_app___Aroot__components -.-> js_app___Aroot__app__repairs
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 3 related parts outside and 8 relations.

```mermaid
flowchart TB
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__lib["folder lib"]:::outside
  subgraph js_app___Aroot__app__repairs ["folder repairs"]
    js_app___Aroot__app__repairs__page_T2etsx["TypeScript file page.tsx"]
    js_app___Aroot__app__repairs___T5bid_T5d["folder [id]"]
    js_app___Aroot__app__repairs__new["folder new"]
  end
  js_app___Aroot__app__repairs__page_T2etsx --> js_app___Aroot__components
  js_app___Aroot__app__repairs__page_T2etsx --> js_app___Aroot__db
  js_app___Aroot__app__repairs___T5bid_T5d --> js_app___Aroot__components
  js_app___Aroot__app__repairs___T5bid_T5d --> js_app___Aroot__db
  js_app___Aroot__app__repairs___T5bid_T5d --> js_app___Aroot__lib
  js_app___Aroot__app__repairs__new --> js_app___Aroot__components
  js_app___Aroot__app__repairs__new --> js_app___Aroot__db
  js_app___Aroot__components -.-> js_app___Aroot__app__repairs__new
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/repairs/page.tsx`](repairs/page~2etsx.md) · All repairs that are not collected yet. · uses 2, used by 0
- [folder `app/repairs/[id]`](repairs/~5bid~5d.md) · No description yet. · uses 3, used by 0
- [folder `app/repairs/new`](repairs/new.md) · No description yet. · uses 2, used by 1
