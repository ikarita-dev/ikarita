---
type: Part
title: "folder apps/shop/app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `apps/shop`](../apps-shop.md) › folder `apps/shop/app`

# folder `apps/shop/app`

- Kind: folder
- Code: [`apps/shop/app/page.tsx`](../../../../apps/shop/app/page.tsx)

## What it does

No description yet.

## Entry points and pages

- Page `/` · [TypeScript file `apps/shop/app/page.tsx`](app/page~2etsx.md) · [`apps/shop/app/page.tsx`](../../../../apps/shop/app/page.tsx)

## Uses

- [folder `apps/shop/lib`](lib.md) · exact · 1 relation of a part inside · [`apps/shop/app/page.tsx:2`](../../../../apps/shop/app/page.tsx#L2)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__apps_shop__app["folder app"]:::this
  js_app__apps_shop__lib["folder lib"]
  js_app__apps_shop__app --> js_app__apps_shop__lib
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__apps_shop__lib["folder lib"]:::outside
  subgraph js_app__apps_shop__app ["folder app"]
    js_app__apps_shop__app__page_T2etsx["TypeScript file page.tsx"]
  end
  js_app__apps_shop__app__page_T2etsx --> js_app__apps_shop__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `apps/shop/app/page.tsx`](app/page~2etsx.md) · The prices. · uses 1, used by 0
