---
type: Part
title: "folder app"
description: "Folder."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `reading-circle`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/api/books/route.ts`](../../../../app/api/books/route.ts)

## What it does

- URLs: `3`

## Entry points and pages

- REST `DELETE /api/books` · [TypeScript file `app/api/books/route.ts`](app/api/books/route~2ets.md) · [`app/api/books/route.ts:7`](../../../../app/api/books/route.ts#L7)
- REST `GET /api/books` · [TypeScript file `app/api/books/route.ts`](app/api/books/route~2ets.md) · [`app/api/books/route.ts:3`](../../../../app/api/books/route.ts#L3)
- Page `/` · [TypeScript file `app/page.tsx`](app/page~2etsx.md) · [`app/page.tsx`](../../../../app/page.tsx)
- Page `/books/[id]` · [TypeScript file `app/books/[id]/page.tsx`](app/books/~5bid~5d/page~2etsx.md) · [`app/books/[id]/page.tsx`](../../../../app/books/%5Bid%5D/page.tsx)

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · 4 relations of parts inside · [`app/api/books/route.ts:4`](../../../../app/api/books/route.ts#L4)
- [folder `lib`](lib.md) · exact · 4 relations of parts inside · [`app/api/books/route.ts:1`](../../../../app/api/books/route.ts#L1)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__app["folder app"]:::this
  js_app___Aroot__lib["folder lib"]
  js_app___Aroot__app --> data_store__database_postgresql
  js_app___Aroot__app --> js_app___Aroot__lib
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__lib["folder lib"]:::outside
  subgraph js_app___Aroot__app ["folder app"]
    js_app___Aroot__app__layout_T2etsx["TypeScript file layout.tsx"]
    js_app___Aroot__app__page_T2etsx["TypeScript file page.tsx"]
    js_app___Aroot__app__api["folder api"]
    js_app___Aroot__app__books["folder books"]
  end
  js_app___Aroot__app__page_T2etsx --> data_store__database_postgresql
  js_app___Aroot__app__page_T2etsx --> js_app___Aroot__lib
  js_app___Aroot__app__api --> data_store__database_postgresql
  js_app___Aroot__app__api --> js_app___Aroot__lib
  js_app___Aroot__app__books --> data_store__database_postgresql
  js_app___Aroot__app__books --> js_app___Aroot__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/layout.tsx`](app/layout~2etsx.md) · No description yet. · uses 0, used by 0
- [TypeScript file `app/page.tsx`](app/page~2etsx.md) · No description yet. · uses 2, used by 0
- [folder `app/api`](app/api.md) · No description yet. · uses 2, used by 0
- [folder `app/books`](app/books.md) · No description yet. · uses 2, used by 0
