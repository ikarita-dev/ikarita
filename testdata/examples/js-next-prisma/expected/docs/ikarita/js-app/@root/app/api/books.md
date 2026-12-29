---
type: Part
title: "folder app/api/books"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Next.js app `reading-circle`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/api`](../api.md) › folder `app/api/books`

# folder `app/api/books`

- Kind: folder
- Code: [`app/api/books/route.ts`](../../../../../../app/api/books/route.ts)

## What it does

No description yet.

## Entry points and pages

- REST `DELETE /api/books` · [TypeScript file `app/api/books/route.ts`](books/route~2ets.md) · [`app/api/books/route.ts:7`](../../../../../../app/api/books/route.ts#L7)
- REST `GET /api/books` · [TypeScript file `app/api/books/route.ts`](books/route~2ets.md) · [`app/api/books/route.ts:3`](../../../../../../app/api/books/route.ts#L3)

## Uses

- [PostgreSQL database `PostgreSQL`](../../../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`app/api/books/route.ts:4`](../../../../../../app/api/books/route.ts#L4)
- [folder `lib`](../../lib.md) · exact · 1 relation of a part inside · [`app/api/books/route.ts:1`](../../../../../../app/api/books/route.ts#L1)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__app__api__books["folder books"]:::this
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__app__api__books --> data_store__database_postgresql
  js_app___Aroot__app__api__books --> js_app___Aroot__lib
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__lib["folder lib"]:::outside
  subgraph js_app___Aroot__app__api__books ["folder books"]
    js_app___Aroot__app__api__books__route_T2ets["TypeScript file route.ts"]
  end
  js_app___Aroot__app__api__books__route_T2ets --> data_store__database_postgresql
  js_app___Aroot__app__api__books__route_T2ets --> js_app___Aroot__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/api/books/route.ts`](books/route~2ets.md) · No description yet. · uses 2, used by 0
