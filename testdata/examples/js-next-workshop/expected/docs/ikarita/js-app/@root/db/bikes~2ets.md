---
type: Part
title: "TypeScript file db/bikes.ts"
description: "The bikes with their repairs."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `bike-workshop`](../../@root.md) › [folder `db`](../db.md) › TypeScript file `db/bikes.ts`

# TypeScript file `db/bikes.ts`

- Kind: TypeScript file
- Code: [`db/bikes.ts`](../../../../../db/bikes.ts)

## What it does

> The bikes with their repairs.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · package `postgres` · [`db/bikes.ts:6`](../../../../../db/bikes.ts#L6)
- [TypeScript file `db/client.ts`](client~2ets.md) · exact · import · [`db/bikes.ts:3`](../../../../../db/bikes.ts#L3)
- [TypeScript file `db/schema.ts`](schema~2ets.md) · exact · import · [`db/bikes.ts:4`](../../../../../db/bikes.ts#L4)

## Used by

- [folder `app`](../app.md) · exact · 4 relations of parts inside · [`app/api/bikes/route.ts:2`](../../../../../app/api/bikes/route.ts#L2)

## Addresses to check

- `/api/bikes`, `/bikes`, `/bikes/[id]`, `/repairs/new`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__db__bikes_T2ets["TypeScript file bikes.ts"]:::this
  js_app___Aroot__db__client_T2ets["TypeScript file client.ts"]
  js_app___Aroot__db__schema_T2ets["TypeScript file schema.ts"]
  js_app___Aroot__app["folder app"]:::outside
  js_app___Aroot__db__bikes_T2ets --> data_store__database_postgresql
  js_app___Aroot__db__bikes_T2ets --> js_app___Aroot__db__client_T2ets
  js_app___Aroot__db__bikes_T2ets --> js_app___Aroot__db__schema_T2ets
  js_app___Aroot__app --> js_app___Aroot__db__bikes_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
