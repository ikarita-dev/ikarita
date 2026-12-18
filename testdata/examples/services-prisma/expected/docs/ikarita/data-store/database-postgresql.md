---
type: Part
title: "PostgreSQL database PostgreSQL"
description: "PostgreSQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › PostgreSQL database `PostgreSQL`

# PostgreSQL database `PostgreSQL`

- Kind: PostgreSQL database
- Code: [`a/package.json:1`](../../../a/package.json#L1)

## Used for

`a › src ›`

- [TypeScript file `a/src/index.ts`](../js-app/a/src/index~2ets.md): Reads the orders. Package `@prisma/client`.

`c › src ›`

- [TypeScript file `c/src/index.ts`](../js-app/c/src/index~2ets.md): Reads the stock. Package `pg`.

## What it does

- Package: `@prisma/client ^5.18.0 in a/package.json`
- Package: `pg ^8.12.0 in c/package.json`
- Prisma schema: [`a/prisma/schema.prisma`](../../../a/prisma/schema.prisma)
- Variable that these files read: `DATABASE_URL`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [library `a`](../js-app/a.md) · exact · package `@prisma/client`, and 1 relation of a part inside · [`a/package.json:1`](../../../a/package.json#L1)
- [library `c`](../js-app/c.md) · exact · package `pg`, and 1 relation of a part inside · [`c/package.json:1`](../../../c/package.json#L1)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  js_app__a("library a")
  js_app__c("library c")
  js_app__a --> data_store__database_postgresql
  js_app__c --> data_store__database_postgresql
  classDef this stroke-width:3px
```
