---
type: Part
title: "folder db"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `bike-desk`](../@root.md) › folder `db`

# folder `db`

- Kind: folder
- Code: [`db/client.ts`](../../../../db/client.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · 3 relations of parts inside · [`db/client.ts:1`](../../../../db/client.ts#L1)

## Used by

- [folder `app`](app.md) · exact · 3 relations of parts inside · [`app/bikes/page.tsx:1`](../../../../app/bikes/page.tsx#L1)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__app["folder app"]
  js_app___Aroot__db["folder db"]:::this
  js_app___Aroot__app --> js_app___Aroot__db
  js_app___Aroot__db --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__app["folder app"]:::outside
  subgraph js_app___Aroot__db ["folder db"]
    js_app___Aroot__db__client_T2ets["TypeScript file client.ts"]
    js_app___Aroot__db__repairs_T2ets["TypeScript file repairs.ts"]
    js_app___Aroot__db__schema_T2ets["TypeScript file schema.ts"]
  end
  js_app___Aroot__db__client_T2ets --> data_store__database_postgresql
  js_app___Aroot__db__repairs_T2ets --> data_store__database_postgresql
  js_app___Aroot__db__repairs_T2ets --> js_app___Aroot__db__client_T2ets
  js_app___Aroot__db__repairs_T2ets --> js_app___Aroot__db__schema_T2ets
  js_app___Aroot__db__schema_T2ets --> data_store__database_postgresql
  js_app___Aroot__app --> js_app___Aroot__db__repairs_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `db/repairs.ts`](db/repairs~2ets.md) · No description yet. · uses 3, used by 1

### Row 2

- [TypeScript file `db/client.ts`](db/client~2ets.md) · No description yet. · uses 1, used by 1
- [TypeScript file `db/schema.ts`](db/schema~2ets.md) · No description yet. · uses 1, used by 1
