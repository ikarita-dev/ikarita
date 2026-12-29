---
type: Part
title: "TypeScript file app/page.tsx"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `reading-circle`](../../@root.md) › [folder `app`](../app.md) › TypeScript file `app/page.tsx`

# TypeScript file `app/page.tsx`

- Kind: TypeScript file
- Code: [`app/page.tsx`](../../../../../app/page.tsx)

## What it does

No description yet.

## Entry points and pages

- Page `/` · [`app/page.tsx`](../../../../../app/page.tsx)

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · package `@prisma/client` · [`app/page.tsx:4`](../../../../../app/page.tsx#L4)
- [folder `lib`](../lib.md) · exact · 1 relation of a part inside · [`app/page.tsx:1`](../../../../../app/page.tsx#L1)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__app__page_T2etsx["TypeScript file page.tsx"]:::this
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__app__page_T2etsx --> data_store__database_postgresql
  js_app___Aroot__app__page_T2etsx --> js_app___Aroot__lib
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
