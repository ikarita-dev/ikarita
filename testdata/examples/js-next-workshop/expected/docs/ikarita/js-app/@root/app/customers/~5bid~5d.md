---
type: Part
title: "folder app/customers/[id]"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Next.js app `bike-workshop`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/customers`](../customers.md) › folder `app/customers/[id]`

# folder `app/customers/[id]`

- Kind: folder
- Code: [`app/customers/[id]/page.tsx`](../../../../../../app/customers/%5Bid%5D/page.tsx)

## What it does

No description yet.

## Entry points and pages

- Page `/customers/[id]` · [TypeScript file `app/customers/[id]/page.tsx`](~5bid~5d/page~2etsx.md) · [`app/customers/[id]/page.tsx`](../../../../../../app/customers/%5Bid%5D/page.tsx)

## Uses

- [folder `db`](../../db.md) · exact · 1 relation of a part inside · [`app/customers/[id]/page.tsx:2`](../../../../../../app/customers/%5Bid%5D/page.tsx#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__customers___T5bid_T5d["folder [id]"]:::this
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__app__customers___T5bid_T5d --> js_app___Aroot__db
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot__db["folder db"]:::outside
  subgraph js_app___Aroot__app__customers___T5bid_T5d ["folder [id]"]
    js_app___Aroot__app__customers___T5bid_T5d__page_T2etsx["TypeScript file page.tsx"]
  end
  js_app___Aroot__app__customers___T5bid_T5d__page_T2etsx --> js_app___Aroot__db
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/customers/[id]/page.tsx`](~5bid~5d/page~2etsx.md) · One customer with the bikes. · uses 1, used by 0
