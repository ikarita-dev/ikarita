---
type: Part
title: "folder apps/shop/lib"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `apps/shop`](../apps-shop.md) › folder `apps/shop/lib`

# folder `apps/shop/lib`

- Kind: folder
- Code: [`apps/shop/lib/prices.ts`](../../../../apps/shop/lib/prices.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [static folder `apps/shop/public`](public.md) · approximate · reads `public`, 1 relation of a part inside · [`apps/shop/lib/prices.ts:4`](../../../../apps/shop/lib/prices.ts#L4)

## Used by

- [folder `apps/shop/app`](app.md) · exact · 1 relation of a part inside · [`apps/shop/app/page.tsx:2`](../../../../apps/shop/app/page.tsx#L2)

## Neighbours

```mermaid
flowchart TB
  js_app__apps_shop__app["folder app"]
  js_app__apps_shop__lib["folder lib"]:::this
  js_app__apps_shop__public["static folder public"]
  js_app__apps_shop__app --> js_app__apps_shop__lib
  js_app__apps_shop__lib -.-> js_app__apps_shop__public
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  js_app__apps_shop__app["folder app"]:::outside
  js_app__apps_shop__public["static folder public"]:::outside
  subgraph js_app__apps_shop__lib ["folder lib"]
    js_app__apps_shop__lib__prices_T2ets["TypeScript file prices.ts"]
  end
  js_app__apps_shop__lib__prices_T2ets -.-> js_app__apps_shop__public
  js_app__apps_shop__app --> js_app__apps_shop__lib__prices_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `apps/shop/lib/prices.ts`](lib/prices~2ets.md) · Reads the prices that the website also serves. · uses 1, used by 1
