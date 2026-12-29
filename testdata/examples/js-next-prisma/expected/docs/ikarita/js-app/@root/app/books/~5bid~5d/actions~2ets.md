---
type: Part
title: "TypeScript file app/books/[id]/actions.ts"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Next.js app `reading-circle`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/books`](../../books.md) › [folder `app/books/[id]`](../~5bid~5d.md) › TypeScript file `app/books/[id]/actions.ts`

# TypeScript file `app/books/[id]/actions.ts`

- Kind: TypeScript file
- Code: [`app/books/[id]/actions.ts`](../../../../../../../app/books/%5Bid%5D/actions.ts)
- Runs in: `server`

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../../../data-store/database-postgresql.md) · exact · package `@prisma/client` · [`app/books/[id]/actions.ts:6`](../../../../../../../app/books/%5Bid%5D/actions.ts#L6)
- [folder `lib`](../../../lib.md) · exact · 1 relation of a part inside · [`app/books/[id]/actions.ts:3`](../../../../../../../app/books/%5Bid%5D/actions.ts#L3)

## Used by

- [TypeScript file `app/books/[id]/page.tsx`](page~2etsx.md) · exact · import, calls `addOpinion` · [`app/books/[id]/page.tsx:2`](../../../../../../../app/books/%5Bid%5D/page.tsx#L2)

## Addresses to check

- `/books/[id]`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__app__books___T5bid_T5d__actions_T2ets["TypeScript file actions.ts"]:::this
  js_app___Aroot__app__books___T5bid_T5d__page_T2etsx["TypeScript file page.tsx"]
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__app__books___T5bid_T5d__actions_T2ets --> data_store__database_postgresql
  js_app___Aroot__app__books___T5bid_T5d__actions_T2ets --> js_app___Aroot__lib
  js_app___Aroot__app__books___T5bid_T5d__page_T2etsx --> js_app___Aroot__app__books___T5bid_T5d__actions_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
