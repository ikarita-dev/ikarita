---
type: Part
title: "TypeScript file db/repairs.ts"
description: "The repairs, from the start to the end."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `bike-workshop`](../../@root.md) › [folder `db`](../db.md) › TypeScript file `db/repairs.ts`

# TypeScript file `db/repairs.ts`

- Kind: TypeScript file
- Code: [`db/repairs.ts`](../../../../../db/repairs.ts)

## What it does

> The repairs, from the start to the end.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · package `postgres` · [`db/repairs.ts:6`](../../../../../db/repairs.ts#L6)
- [TypeScript file `db/client.ts`](client~2ets.md) · exact · import · [`db/repairs.ts:3`](../../../../../db/repairs.ts#L3)
- [TypeScript file `db/schema.ts`](schema~2ets.md) · exact · import · [`db/repairs.ts:4`](../../../../../db/repairs.ts#L4)

## Used by

- [folder `app`](../app.md) · exact · 5 relations of parts inside · [`app/page.tsx:3`](../../../../../app/page.tsx#L3)
- [folder `lib`](../lib.md) · exact · 1 relation of a part inside · [`lib/mail.ts:4`](../../../../../lib/mail.ts#L4)

## Addresses to check

- `/`, `/repairs`, `/repairs/[id]`, `/repairs/new`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__db__client_T2ets["TypeScript file client.ts"]
  js_app___Aroot__db__repairs_T2ets["TypeScript file repairs.ts"]:::this
  js_app___Aroot__db__schema_T2ets["TypeScript file schema.ts"]
  js_app___Aroot__app["folder app"]:::outside
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__db__repairs_T2ets --> data_store__database_postgresql
  js_app___Aroot__db__repairs_T2ets --> js_app___Aroot__db__client_T2ets
  js_app___Aroot__db__repairs_T2ets --> js_app___Aroot__db__schema_T2ets
  js_app___Aroot__app --> js_app___Aroot__db__repairs_T2ets
  js_app___Aroot__lib --> js_app___Aroot__db__repairs_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
