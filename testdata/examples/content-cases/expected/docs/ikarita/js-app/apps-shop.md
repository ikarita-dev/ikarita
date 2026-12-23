---
type: Part
title: "Next.js app apps/shop"
description: "The website shop."
x-ikarita-format: "1"
---

[Map](../README.md) › Next.js app `apps/shop`

# Next.js app `apps/shop`

- Kind: Next.js app
- Output: website
- Code: [`apps/shop/package.json`](../../../apps/shop/package.json)
- Tags: `next`

## What it does

The `description` in `package.json`: The website shop.

## Entry points and pages

- Page `/` · [TypeScript file `apps/shop/app/page.tsx`](apps-shop/app/page~2etsx.md) · [`apps/shop/app/page.tsx`](../../../apps/shop/app/page.tsx)

## Uses

None.

## Used by

- [Next.js app `apps/web`](apps-web.md) · approximate · reads `public`, 1 relation of a part inside · [`apps/web/lib/prices.ts:5`](../../../apps/web/lib/prices.ts#L5)

## Neighbours

```mermaid
flowchart TB
  js_app__apps_shop("Next.js app apps/shop · website"):::this
  js_app__apps_web("Next.js app apps/web · website")
  js_app__apps_web -.-> js_app__apps_shop
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 3 relations.

```mermaid
flowchart TB
  js_app__apps_web("Next.js app apps/web · website"):::outside
  subgraph js_app__apps_shop ["Next.js app apps/shop · website"]
    js_app__apps_shop__app["folder app"]
    js_app__apps_shop__lib["folder lib"]
    js_app__apps_shop__public["static folder public"]
  end
  js_app__apps_web -.-> js_app__apps_shop__public
  js_app__apps_shop__app --> js_app__apps_shop__lib
  js_app__apps_shop__lib -.-> js_app__apps_shop__public
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `apps/shop/app`](apps-shop/app.md) · No description yet. · uses 1, used by 0

### Row 2

- [folder `apps/shop/lib`](apps-shop/lib.md) · No description yet. · uses 1, used by 1
- [static folder `apps/shop/public`](apps-shop/public.md) · Static folder: files `1 .json`. · uses 0, used by 2
