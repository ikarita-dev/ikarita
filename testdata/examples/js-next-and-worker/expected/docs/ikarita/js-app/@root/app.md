---
type: Part
title: "folder app"
description: "Folder."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `bike-desk`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/bikes/page.tsx`](../../../../app/bikes/page.tsx)

## What it does

- URLs: `3`

## Entry points and pages

- Page `/` · [TypeScript file `app/page.tsx`](app/page~2etsx.md) · [`app/page.tsx`](../../../../app/page.tsx)
- Page `/bikes` · [TypeScript file `app/bikes/page.tsx`](app/bikes/page~2etsx.md) · [`app/bikes/page.tsx`](../../../../app/bikes/page.tsx)
- Page `/repairs/new` · [TypeScript file `app/repairs/new/page.tsx`](app/repairs/new/page~2etsx.md) · [`app/repairs/new/page.tsx`](../../../../app/repairs/new/page.tsx)

## Uses

- [library `packages/money`](../packages-money.md) · exact · 1 relation of a part inside · [`app/bikes/page.tsx:2`](../../../../app/bikes/page.tsx#L2)
- [folder `db`](db.md) · exact · 3 relations of parts inside · [`app/bikes/page.tsx:1`](../../../../app/bikes/page.tsx#L1)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__packages_money("library packages/money"):::outside
  js_app___Aroot__app["folder app"]:::this
  js_app___Aroot__db["folder db"]
  js_app___Aroot__app --> js_app__packages_money
  js_app___Aroot__app --> js_app___Aroot__db
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  js_app__packages_money("library packages/money"):::outside
  js_app___Aroot__db["folder db"]:::outside
  subgraph js_app___Aroot__app ["folder app"]
    js_app___Aroot__app__layout_T2etsx["TypeScript file layout.tsx"]
    js_app___Aroot__app__page_T2etsx["TypeScript file page.tsx"]
    js_app___Aroot__app__bikes["folder bikes"]
    js_app___Aroot__app__repairs["folder repairs"]
  end
  js_app___Aroot__app__page_T2etsx --> js_app___Aroot__db
  js_app___Aroot__app__bikes --> js_app__packages_money
  js_app___Aroot__app__bikes --> js_app___Aroot__db
  js_app___Aroot__app__repairs --> js_app___Aroot__db
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/layout.tsx`](app/layout~2etsx.md) · No description yet. · uses 0, used by 0
- [TypeScript file `app/page.tsx`](app/page~2etsx.md) · No description yet. · uses 1, used by 0
- [folder `app/bikes`](app/bikes.md) · No description yet. · uses 2, used by 0
- [folder `app/repairs`](app/repairs.md) · No description yet. · uses 1, used by 0
