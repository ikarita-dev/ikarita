---
type: Part
title: "TypeScript file app/api/books/route.ts"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Next.js app `reading-circle`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/api`](../../api.md) › [folder `app/api/books`](../books.md) › TypeScript file `app/api/books/route.ts`

# TypeScript file `app/api/books/route.ts`

- Kind: TypeScript file
- Code: [`app/api/books/route.ts`](../../../../../../../app/api/books/route.ts)

## What it does

No description yet.

## Entry points and pages

- REST `DELETE /api/books` · [`app/api/books/route.ts:7`](../../../../../../../app/api/books/route.ts#L7)
- REST `GET /api/books` · [`app/api/books/route.ts:3`](../../../../../../../app/api/books/route.ts#L3)

## Uses

- [PostgreSQL database `PostgreSQL`](../../../../../data-store/database-postgresql.md) · exact · package `@prisma/client` · [`app/api/books/route.ts:4`](../../../../../../../app/api/books/route.ts#L4)
- [folder `lib`](../../../lib.md) · exact · 1 relation of a part inside · [`app/api/books/route.ts:1`](../../../../../../../app/api/books/route.ts#L1)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__app__api__books__route_T2ets["TypeScript file route.ts"]:::this
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__app__api__books__route_T2ets --> data_store__database_postgresql
  js_app___Aroot__app__api__books__route_T2ets --> js_app___Aroot__lib
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
