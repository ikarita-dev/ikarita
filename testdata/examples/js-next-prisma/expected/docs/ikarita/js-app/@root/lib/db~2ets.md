---
type: Part
title: "TypeScript file lib/db.ts"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `reading-circle`](../../@root.md) › [folder `lib`](../lib.md) › TypeScript file `lib/db.ts`

# TypeScript file `lib/db.ts`

- Kind: TypeScript file
- Code: [`lib/db.ts`](../../../../../lib/db.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · package `@prisma/client` · [`lib/db.ts:1`](../../../../../lib/db.ts#L1)

## Used by

- [folder `app`](../app.md) · exact · 4 relations of parts inside · [`app/api/books/route.ts:1`](../../../../../app/api/books/route.ts#L1)

## Addresses to check

- `/`, `/api/books`, `/books/[id]`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__lib__db_T2ets["TypeScript file db.ts"]:::this
  js_app___Aroot__app["folder app"]:::outside
  js_app___Aroot__lib__db_T2ets --> data_store__database_postgresql
  js_app___Aroot__app --> js_app___Aroot__lib__db_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
