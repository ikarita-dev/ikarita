---
type: Part
title: "folder apps/web/lib"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `apps/web`](../apps-web.md) › folder `apps/web/lib`

# folder `apps/web/lib`

- Kind: folder
- Code: [`apps/web/lib/prices.ts`](../../../../apps/web/lib/prices.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Next.js app `apps/shop`](../apps-shop.md) · approximate · reads `public`, 1 relation of a part inside · [`apps/web/lib/prices.ts:5`](../../../../apps/web/lib/prices.ts#L5)

## Used by

- [folder `apps/web/app`](app.md) · exact · 1 relation of a part inside · [`apps/web/app/page.tsx:2`](../../../../apps/web/app/page.tsx#L2)

## Neighbours

```mermaid
flowchart TB
  js_app__apps_shop("Next.js app apps/shop · website"):::outside
  js_app__apps_web__app["folder app"]
  js_app__apps_web__lib["folder lib"]:::this
  js_app__apps_web__app --> js_app__apps_web__lib
  js_app__apps_web__lib -.-> js_app__apps_shop
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  js_app__apps_shop("Next.js app apps/shop · website"):::outside
  js_app__apps_web__app["folder app"]:::outside
  subgraph js_app__apps_web__lib ["folder lib"]
    js_app__apps_web__lib__prices_T2ets["TypeScript file prices.ts"]
  end
  js_app__apps_web__lib__prices_T2ets -.-> js_app__apps_shop
  js_app__apps_web__app --> js_app__apps_web__lib__prices_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `apps/web/lib/prices.ts`](lib/prices~2ets.md) · Reads the prices of the shop. · uses 1, used by 1
