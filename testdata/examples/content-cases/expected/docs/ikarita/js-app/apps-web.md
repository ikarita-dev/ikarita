---
type: Part
title: "Next.js app apps/web"
description: "The website web."
x-ikarita-format: "1"
---

[Map](../README.md) › Next.js app `apps/web`

# Next.js app `apps/web`

- Kind: Next.js app
- Output: website
- Code: [`apps/web/package.json`](../../../apps/web/package.json)
- Tags: `next`

## What it does

The `description` in `package.json`: The website web.

## Entry points and pages

- Page `/` · [TypeScript file `apps/web/app/page.tsx`](apps-web/app/page~2etsx.md) · [`apps/web/app/page.tsx`](../../../apps/web/app/page.tsx)

## Uses

- [Next.js app `apps/shop`](apps-shop.md) · approximate · reads `public`, 1 relation of a part inside · [`apps/web/lib/prices.ts:5`](../../../apps/web/lib/prices.ts#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__apps_shop("Next.js app apps/shop · website")
  js_app__apps_web("Next.js app apps/web · website"):::this
  js_app__apps_web -.-> js_app__apps_shop
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  js_app__apps_shop("Next.js app apps/shop · website"):::outside
  subgraph js_app__apps_web ["Next.js app apps/web · website"]
    js_app__apps_web__app["folder app"]
    js_app__apps_web__lib["folder lib"]
  end
  js_app__apps_web__app --> js_app__apps_web__lib
  js_app__apps_web__lib -.-> js_app__apps_shop
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `apps/web/app`](apps-web/app.md) · No description yet. · uses 1, used by 0

### Row 2

- [folder `apps/web/lib`](apps-web/lib.md) · No description yet. · uses 1, used by 1
