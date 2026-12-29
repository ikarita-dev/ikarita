---
type: Part
title: "PostgreSQL database PostgreSQL"
description: "PostgreSQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › PostgreSQL database `PostgreSQL`

# PostgreSQL database `PostgreSQL`

- Kind: PostgreSQL database
- Code: [`package.json:7`](../../../package.json#L7)

## Used for

`reading-circle › app ›`

- [TypeScript file `app/page.tsx`](../js-app/@root/app/page~2etsx.md): No description yet. Package `@prisma/client`.

`reading-circle › app › api › books ›`

- [TypeScript file `app/api/books/route.ts`](../js-app/@root/app/api/books/route~2ets.md): No description yet. Package `@prisma/client`.

`reading-circle › app › books › [id] ›`

- [TypeScript file `app/books/[id]/actions.ts`](../js-app/@root/app/books/~5bid~5d/actions~2ets.md): No description yet. Package `@prisma/client`.
- [TypeScript file `app/books/[id]/page.tsx`](../js-app/@root/app/books/~5bid~5d/page~2etsx.md): No description yet. Package `@prisma/client`.

`reading-circle › lib ›`

- [TypeScript file `lib/db.ts`](../js-app/@root/lib/db~2ets.md): No description yet. Package `@prisma/client`.

## What it does

- Package: `@prisma/client ^7.0.0 in package.json`
- engine set in: [`prisma/schema.prisma`](../../../prisma/schema.prisma)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Next.js app `reading-circle`](../js-app/@root.md) · exact · package `@prisma/client`, and 5 relations of parts inside · [`package.json:7`](../../../package.json#L7)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  js_app___Aroot("Next.js app reading-circle · website")
  js_app___Aroot --> data_store__database_postgresql
  classDef this stroke-width:3px
```
