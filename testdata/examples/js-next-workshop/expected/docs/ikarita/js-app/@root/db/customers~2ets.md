---
type: Part
title: "TypeScript file db/customers.ts"
description: "The customers with their bikes."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `bike-workshop`](../../@root.md) › [folder `db`](../db.md) › TypeScript file `db/customers.ts`

# TypeScript file `db/customers.ts`

- Kind: TypeScript file
- Code: [`db/customers.ts`](../../../../../db/customers.ts)

## What it does

> The customers with their bikes.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · package `postgres` · [`db/customers.ts:6`](../../../../../db/customers.ts#L6)
- [TypeScript file `db/client.ts`](client~2ets.md) · exact · import · [`db/customers.ts:3`](../../../../../db/customers.ts#L3)
- [TypeScript file `db/schema.ts`](schema~2ets.md) · exact · import · [`db/customers.ts:4`](../../../../../db/customers.ts#L4)

## Used by

- [folder `app`](../app.md) · exact · 2 relations of parts inside · [`app/customers/[id]/page.tsx:2`](../../../../../app/customers/%5Bid%5D/page.tsx#L2)
- [folder `lib`](../lib.md) · exact · 1 relation of a part inside · [`lib/mail.ts:3`](../../../../../lib/mail.ts#L3)

## Addresses to check

- `/customers`, `/customers/[id]`, `/repairs/[id]`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__db__client_T2ets["TypeScript file client.ts"]
  js_app___Aroot__db__customers_T2ets["TypeScript file customers.ts"]:::this
  js_app___Aroot__db__schema_T2ets["TypeScript file schema.ts"]
  js_app___Aroot__app["folder app"]:::outside
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__db__customers_T2ets --> data_store__database_postgresql
  js_app___Aroot__db__customers_T2ets --> js_app___Aroot__db__client_T2ets
  js_app___Aroot__db__customers_T2ets --> js_app___Aroot__db__schema_T2ets
  js_app___Aroot__app --> js_app___Aroot__db__customers_T2ets
  js_app___Aroot__lib --> js_app___Aroot__db__customers_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
