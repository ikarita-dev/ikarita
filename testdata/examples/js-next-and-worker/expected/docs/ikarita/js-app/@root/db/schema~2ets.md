---
type: Part
title: "TypeScript file db/schema.ts"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `bike-desk`](../../@root.md) › [folder `db`](../db.md) › TypeScript file `db/schema.ts`

# TypeScript file `db/schema.ts`

- Kind: TypeScript file
- Code: [`db/schema.ts`](../../../../../db/schema.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · package `drizzle-orm/pg-core` · [`db/schema.ts:1`](../../../../../db/schema.ts#L1)

## Used by

- [TypeScript file `db/repairs.ts`](repairs~2ets.md) · exact · import · [`db/repairs.ts:3`](../../../../../db/repairs.ts#L3)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `/`, `/bikes`, `/repairs/new`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__db__repairs_T2ets["TypeScript file repairs.ts"]
  js_app___Aroot__db__schema_T2ets["TypeScript file schema.ts"]:::this
  js_app___Aroot__db__repairs_T2ets --> js_app___Aroot__db__schema_T2ets
  js_app___Aroot__db__schema_T2ets --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
