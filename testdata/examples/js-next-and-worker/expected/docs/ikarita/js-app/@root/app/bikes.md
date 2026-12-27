---
type: Part
title: "folder app/bikes"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `bike-desk`](../../@root.md) › [folder `app`](../app.md) › folder `app/bikes`

# folder `app/bikes`

- Kind: folder
- Code: [`app/bikes/page.tsx`](../../../../../app/bikes/page.tsx)

## What it does

No description yet.

## Entry points and pages

- Page `/bikes` · [TypeScript file `app/bikes/page.tsx`](bikes/page~2etsx.md) · [`app/bikes/page.tsx`](../../../../../app/bikes/page.tsx)

## Uses

- [library `packages/money`](../../packages-money.md) · exact · 1 relation of a part inside · [`app/bikes/page.tsx:2`](../../../../../app/bikes/page.tsx#L2)
- [folder `db`](../db.md) · exact · 1 relation of a part inside · [`app/bikes/page.tsx:1`](../../../../../app/bikes/page.tsx#L1)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__packages_money("library packages/money"):::outside
  js_app___Aroot__app__bikes["folder bikes"]:::this
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__app__bikes --> js_app__packages_money
  js_app___Aroot__app__bikes --> js_app___Aroot__db
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  js_app__packages_money("library packages/money"):::outside
  js_app___Aroot__db["folder db"]:::outside
  subgraph js_app___Aroot__app__bikes ["folder bikes"]
    js_app___Aroot__app__bikes__page_T2etsx["TypeScript file page.tsx"]
  end
  js_app___Aroot__app__bikes__page_T2etsx --> js_app__packages_money
  js_app___Aroot__app__bikes__page_T2etsx --> js_app___Aroot__db
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/bikes/page.tsx`](bikes/page~2etsx.md) · No description yet. · uses 2, used by 0
