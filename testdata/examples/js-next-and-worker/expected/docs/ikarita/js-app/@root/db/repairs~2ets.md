---
type: Part
title: "TypeScript file db/repairs.ts"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `bike-desk`](../../@root.md) › [folder `db`](../db.md) › TypeScript file `db/repairs.ts`

# TypeScript file `db/repairs.ts`

- Kind: TypeScript file
- Code: [`db/repairs.ts`](../../../../../db/repairs.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · package `postgres` · [`db/repairs.ts:4`](../../../../../db/repairs.ts#L4)
- [TypeScript file `db/client.ts`](client~2ets.md) · exact · import · [`db/repairs.ts:2`](../../../../../db/repairs.ts#L2)
- [TypeScript file `db/schema.ts`](schema~2ets.md) · exact · import · [`db/repairs.ts:3`](../../../../../db/repairs.ts#L3)

## Used by

- [folder `app`](../app.md) · exact · 3 relations of parts inside · [`app/bikes/page.tsx:1`](../../../../../app/bikes/page.tsx#L1)

## Addresses to check

- `/`, `/bikes`, `/repairs/new`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__db__client_T2ets["TypeScript file client.ts"]
  js_app___Aroot__db__repairs_T2ets["TypeScript file repairs.ts"]:::this
  js_app___Aroot__db__schema_T2ets["TypeScript file schema.ts"]
  js_app___Aroot__app["folder app"]:::outside
  js_app___Aroot__db__repairs_T2ets --> data_store__database_postgresql
  js_app___Aroot__db__repairs_T2ets --> js_app___Aroot__db__client_T2ets
  js_app___Aroot__db__repairs_T2ets --> js_app___Aroot__db__schema_T2ets
  js_app___Aroot__app --> js_app___Aroot__db__repairs_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
