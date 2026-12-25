---
type: Part
title: "TypeScript file db/client.ts"
description: "The connection to the database."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `bike-workshop`](../../@root.md) › [folder `db`](../db.md) › TypeScript file `db/client.ts`

# TypeScript file `db/client.ts`

- Kind: TypeScript file
- Code: [`db/client.ts`](../../../../../db/client.ts)

## What it does

> The connection to the database.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · package `drizzle-orm/postgres-js`, package `postgres` · [`db/client.ts:2`](../../../../../db/client.ts#L2)
- [TypeScript file `db/schema.ts`](schema~2ets.md) · exact · import · [`db/client.ts:4`](../../../../../db/client.ts#L4)

## Used by

- [TypeScript file `db/bikes.ts`](bikes~2ets.md) · exact · import · [`db/bikes.ts:3`](../../../../../db/bikes.ts#L3)
- [TypeScript file `db/customers.ts`](customers~2ets.md) · exact · import · [`db/customers.ts:3`](../../../../../db/customers.ts#L3)
- [TypeScript file `db/invoices.ts`](invoices~2ets.md) · exact · import · [`db/invoices.ts:3`](../../../../../db/invoices.ts#L3)
- [TypeScript file `db/repairs.ts`](repairs~2ets.md) · exact · import · [`db/repairs.ts:3`](../../../../../db/repairs.ts#L3)
- [folder `lib`](../lib.md) · exact · 1 relation of a part inside · [`lib/session.ts:4`](../../../../../lib/session.ts#L4)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `/`, `/api/bikes`, `/api/payments`, `/bikes`, `/bikes/[id]`, `/customers`, `/customers/[id]`, `/invoices/[id]`, `/login`, `/repairs`, `/repairs/[id]`, `/repairs/new`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__db__bikes_T2ets["TypeScript file bikes.ts"]
  js_app___Aroot__db__client_T2ets["TypeScript file client.ts"]:::this
  js_app___Aroot__db__customers_T2ets["TypeScript file customers.ts"]
  js_app___Aroot__db__invoices_T2ets["TypeScript file invoices.ts"]
  js_app___Aroot__db__repairs_T2ets["TypeScript file repairs.ts"]
  js_app___Aroot__db__schema_T2ets["TypeScript file schema.ts"]
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__db__bikes_T2ets --> js_app___Aroot__db__client_T2ets
  js_app___Aroot__db__client_T2ets --> data_store__database_postgresql
  js_app___Aroot__db__client_T2ets --> js_app___Aroot__db__schema_T2ets
  js_app___Aroot__db__customers_T2ets --> js_app___Aroot__db__client_T2ets
  js_app___Aroot__db__invoices_T2ets --> js_app___Aroot__db__client_T2ets
  js_app___Aroot__db__repairs_T2ets --> js_app___Aroot__db__client_T2ets
  js_app___Aroot__lib --> js_app___Aroot__db__client_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
