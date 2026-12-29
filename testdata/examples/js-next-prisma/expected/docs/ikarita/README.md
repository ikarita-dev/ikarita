---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## The path of a request

In [Next.js app `reading-circle`](js-app/@root.md):

- The way in: [folder `app`](js-app/@root/app.md) · URLs: 3
- The code that answers: [folder `app`](js-app/@root/app.md)
- The pages: [folder `app`](js-app/@root/app.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that use its file: check them after a change of it. An address that uses it only through a URL that the code makes from a variable, a rewrite or a job is not in this list.

## What the map did not look for

- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls to a route of a Next.js app with a variable in place of a fixed word, or with an address from a property, an object or a function
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tables of a Next.js app that do not come from Prisma or Drizzle
- tests, examples, benchmarks and build scripts

## Descriptions

11 of 12 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [TypeScript file `app/api/books/route.ts`](js-app/@root/app/api/books/route~2ets.md) · [`app/api/books/route.ts`](../../app/api/books/route.ts)
- [TypeScript file `app/books/[id]/actions.ts`](js-app/@root/app/books/~5bid~5d/actions~2ets.md) · [`app/books/[id]/actions.ts`](../../app/books/%5Bid%5D/actions.ts)
- [TypeScript file `app/books/[id]/page.tsx`](js-app/@root/app/books/~5bid~5d/page~2etsx.md) · [`app/books/[id]/page.tsx`](../../app/books/%5Bid%5D/page.tsx)
- [TypeScript file `app/layout.tsx`](js-app/@root/app/layout~2etsx.md) · [`app/layout.tsx`](../../app/layout.tsx)
- [TypeScript file `app/page.tsx`](js-app/@root/app/page~2etsx.md) · [`app/page.tsx`](../../app/page.tsx)
- [TypeScript file `lib/db.ts`](js-app/@root/lib/db~2ets.md) · [`lib/db.ts`](../../lib/db.ts)
- [folder `app/api`](js-app/@root/app/api.md) · [`app/api/books/route.ts`](../../app/api/books/route.ts)
- [folder `app/api/books`](js-app/@root/app/api/books.md) · [`app/api/books/route.ts`](../../app/api/books/route.ts)
- [folder `app/books`](js-app/@root/app/books.md) · [`app/books/[id]/actions.ts`](../../app/books/%5Bid%5D/actions.ts)
- [folder `app/books/[id]`](js-app/@root/app/books/~5bid~5d.md) · [`app/books/[id]/actions.ts`](../../app/books/%5Bid%5D/actions.ts)
- [folder `lib`](js-app/@root/lib.md) · [`lib/db.ts`](../../lib/db.ts)

## The top of the repository

The top of the repository has 2 parts and 1 relation.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  js_app___Aroot("Next.js app reading-circle · website")
  js_app___Aroot --> data_store__database_postgresql
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Next.js app `reading-circle`](js-app/@root.md) · website · The books that a reading circle reads, and what each member says. · uses 1, used by 0

### Row 2

- [PostgreSQL database `PostgreSQL`](data-store/database-postgresql.md) · PostgreSQL database. · uses 0, used by 1
