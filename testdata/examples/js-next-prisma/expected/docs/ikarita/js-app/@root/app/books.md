---
type: Part
title: "folder app/books"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `reading-circle`](../../@root.md) › [folder `app`](../app.md) › folder `app/books`

# folder `app/books`

- Kind: folder
- Code: [`app/books/[id]/actions.ts`](../../../../../app/books/%5Bid%5D/actions.ts)

## What it does

No description yet.

## Entry points and pages

- Page `/books/[id]` · [TypeScript file `app/books/[id]/page.tsx`](books/~5bid~5d/page~2etsx.md) · [`app/books/[id]/page.tsx`](../../../../../app/books/%5Bid%5D/page.tsx)

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · 2 relations of parts inside · [`app/books/[id]/actions.ts:6`](../../../../../app/books/%5Bid%5D/actions.ts#L6)
- [folder `lib`](../lib.md) · exact · 2 relations of parts inside · [`app/books/[id]/actions.ts:3`](../../../../../app/books/%5Bid%5D/actions.ts#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__app__books["folder books"]:::this
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__app__books --> data_store__database_postgresql
  js_app___Aroot__app__books --> js_app___Aroot__lib
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__lib["folder lib"]:::outside
  subgraph js_app___Aroot__app__books ["folder books"]
    js_app___Aroot__app__books___T5bid_T5d["folder [id]"]
  end
  js_app___Aroot__app__books___T5bid_T5d --> data_store__database_postgresql
  js_app___Aroot__app__books___T5bid_T5d --> js_app___Aroot__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app/books/[id]`](books/~5bid~5d.md) · No description yet. · uses 2, used by 0
