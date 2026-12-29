---
type: Part
title: "TypeScript file app/books/[id]/page.tsx"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Next.js app `reading-circle`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/books`](../../books.md) › [folder `app/books/[id]`](../~5bid~5d.md) › TypeScript file `app/books/[id]/page.tsx`

# TypeScript file `app/books/[id]/page.tsx`

- Kind: TypeScript file
- Code: [`app/books/[id]/page.tsx`](../../../../../../../app/books/%5Bid%5D/page.tsx)

## What it does

No description yet.

## Entry points and pages

- Page `/books/[id]` · [`app/books/[id]/page.tsx`](../../../../../../../app/books/%5Bid%5D/page.tsx)

## Uses

- [PostgreSQL database `PostgreSQL`](../../../../../data-store/database-postgresql.md) · exact · package `@prisma/client` · [`app/books/[id]/page.tsx:6`](../../../../../../../app/books/%5Bid%5D/page.tsx#L6)
- [TypeScript file `app/books/[id]/actions.ts`](actions~2ets.md) · exact · import, calls `addOpinion` · [`app/books/[id]/page.tsx:2`](../../../../../../../app/books/%5Bid%5D/page.tsx#L2)
- [folder `lib`](../../../lib.md) · exact · 1 relation of a part inside · [`app/books/[id]/page.tsx:1`](../../../../../../../app/books/%5Bid%5D/page.tsx#L1)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__app__books___T5bid_T5d__actions_T2ets["TypeScript file actions.ts"]
  js_app___Aroot__app__books___T5bid_T5d__page_T2etsx["TypeScript file page.tsx"]:::this
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__app__books___T5bid_T5d__page_T2etsx --> data_store__database_postgresql
  js_app___Aroot__app__books___T5bid_T5d__page_T2etsx --> js_app___Aroot__app__books___T5bid_T5d__actions_T2ets
  js_app___Aroot__app__books___T5bid_T5d__page_T2etsx --> js_app___Aroot__lib
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
