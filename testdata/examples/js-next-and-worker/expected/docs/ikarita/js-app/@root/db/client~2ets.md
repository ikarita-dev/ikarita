---
type: Part
title: "TypeScript file db/client.ts"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `bike-desk`](../../@root.md) › [folder `db`](../db.md) › TypeScript file `db/client.ts`

# TypeScript file `db/client.ts`

- Kind: TypeScript file
- Code: [`db/client.ts`](../../../../../db/client.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · package `drizzle-orm/postgres-js`, package `postgres` · [`db/client.ts:1`](../../../../../db/client.ts#L1)

## Used by

- [TypeScript file `db/repairs.ts`](repairs~2ets.md) · exact · import · [`db/repairs.ts:2`](../../../../../db/repairs.ts#L2)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `/`, `/bikes`, `/repairs/new`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__db__client_T2ets["TypeScript file client.ts"]:::this
  js_app___Aroot__db__repairs_T2ets["TypeScript file repairs.ts"]
  js_app___Aroot__db__client_T2ets --> data_store__database_postgresql
  js_app___Aroot__db__repairs_T2ets --> js_app___Aroot__db__client_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
