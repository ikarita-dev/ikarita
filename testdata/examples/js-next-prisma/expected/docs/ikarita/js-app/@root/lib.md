---
type: Part
title: "folder lib"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `reading-circle`](../@root.md) › folder `lib`

# folder `lib`

- Kind: folder
- Code: [`lib/db.ts`](../../../../lib/db.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`lib/db.ts:1`](../../../../lib/db.ts#L1)

## Used by

- [folder `app`](app.md) · exact · 4 relations of parts inside · [`app/api/books/route.ts:1`](../../../../app/api/books/route.ts#L1)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__app["folder app"]
  js_app___Aroot__lib["folder lib"]:::this
  js_app___Aroot__app --> js_app___Aroot__lib
  js_app___Aroot__lib --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__app["folder app"]:::outside
  subgraph js_app___Aroot__lib ["folder lib"]
    js_app___Aroot__lib__db_T2ets["TypeScript file db.ts"]
  end
  js_app___Aroot__lib__db_T2ets --> data_store__database_postgresql
  js_app___Aroot__app --> js_app___Aroot__lib__db_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `lib/db.ts`](lib/db~2ets.md) · No description yet. · uses 1, used by 1
