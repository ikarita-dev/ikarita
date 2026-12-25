---
type: Part
title: "TypeScript file db/invoices.ts"
description: "The invoices of the repairs."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `bike-workshop`](../../@root.md) › [folder `db`](../db.md) › TypeScript file `db/invoices.ts`

# TypeScript file `db/invoices.ts`

- Kind: TypeScript file
- Code: [`db/invoices.ts`](../../../../../db/invoices.ts)

## What it does

> The invoices of the repairs.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · package `postgres` · [`db/invoices.ts:7`](../../../../../db/invoices.ts#L7)
- [TypeScript file `db/client.ts`](client~2ets.md) · exact · import · [`db/invoices.ts:3`](../../../../../db/invoices.ts#L3)
- [TypeScript file `db/schema.ts`](schema~2ets.md) · exact · import · [`db/invoices.ts:4`](../../../../../db/invoices.ts#L4)

## Used by

- [folder `app`](../app.md) · exact · 4 relations of parts inside · [`app/api/payments/route.ts:2`](../../../../../app/api/payments/route.ts#L2)

## Addresses to check

- `/api/payments`, `/invoices/[id]`, `/repairs/[id]`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__db__client_T2ets["TypeScript file client.ts"]
  js_app___Aroot__db__invoices_T2ets["TypeScript file invoices.ts"]:::this
  js_app___Aroot__db__schema_T2ets["TypeScript file schema.ts"]
  js_app___Aroot__app["folder app"]:::outside
  js_app___Aroot__db__invoices_T2ets --> data_store__database_postgresql
  js_app___Aroot__db__invoices_T2ets --> js_app___Aroot__db__client_T2ets
  js_app___Aroot__db__invoices_T2ets --> js_app___Aroot__db__schema_T2ets
  js_app___Aroot__app --> js_app___Aroot__db__invoices_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
