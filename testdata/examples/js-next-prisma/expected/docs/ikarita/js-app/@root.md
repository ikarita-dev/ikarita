---
type: Part
title: "Next.js app reading-circle"
description: "The books that a reading circle reads, and what each member says."
x-ikarita-format: "1"
---

[Map](../README.md) › Next.js app `reading-circle`

# Next.js app `reading-circle`

- Kind: Next.js app
- Output: website
- Code: [`package.json`](../../../package.json)
- Tags: `@prisma/client`, `next`, `react`

## What it does

The `description` in `package.json`: The books that a reading circle reads, and what each member says.

## Entry points and pages

- REST `DELETE /api/books` · [TypeScript file `app/api/books/route.ts`](@root/app/api/books/route~2ets.md) · [`app/api/books/route.ts:7`](../../../app/api/books/route.ts#L7)
- REST `GET /api/books` · [TypeScript file `app/api/books/route.ts`](@root/app/api/books/route~2ets.md) · [`app/api/books/route.ts:3`](../../../app/api/books/route.ts#L3)
- Page `/` · [TypeScript file `app/page.tsx`](@root/app/page~2etsx.md) · [`app/page.tsx`](../../../app/page.tsx)
- Page `/books/[id]` · [TypeScript file `app/books/[id]/page.tsx`](@root/app/books/~5bid~5d/page~2etsx.md) · [`app/books/[id]/page.tsx`](../../../app/books/%5Bid%5D/page.tsx)

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `@prisma/client`, and 5 relations of parts inside · [`package.json:7`](../../../package.json#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  js_app___Aroot("Next.js app reading-circle · website"):::this
  js_app___Aroot --> data_store__database_postgresql
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  subgraph js_app___Aroot ["Next.js app reading-circle · website"]
    js_app___Aroot__app["folder app"]
    js_app___Aroot__lib["folder lib"]
  end
  js_app___Aroot__app --> data_store__database_postgresql
  js_app___Aroot__app --> js_app___Aroot__lib
  js_app___Aroot__lib --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app`](@root/app.md) · Folder. · uses 2, used by 0

### Row 2

- [folder `lib`](@root/lib.md) · No description yet. · uses 1, used by 1
