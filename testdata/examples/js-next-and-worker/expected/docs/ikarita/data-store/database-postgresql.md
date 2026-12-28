---
type: Part
title: "PostgreSQL database PostgreSQL"
description: "PostgreSQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › PostgreSQL database `PostgreSQL`

# PostgreSQL database `PostgreSQL`

- Kind: PostgreSQL database
- Code: [`package.json:10`](../../../package.json#L10)

## Used for

`bike-desk › db ›`

- [TypeScript file `db/client.ts`](../js-app/@root/db/client~2ets.md): No description yet. Package `drizzle-orm/postgres-js`, package `postgres`.
- [TypeScript file `db/repairs.ts`](../js-app/@root/db/repairs~2ets.md): No description yet. Package `postgres`.
- [TypeScript file `db/schema.ts`](../js-app/@root/db/schema~2ets.md): No description yet. Package `drizzle-orm/pg-core`.

## What it does

- Package: `drizzle-orm ^0.45.0 in package.json`
- Package: `postgres ^3.4.0 in package.json`
- Variable that these files read: `DATABASE_URL`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Next.js app `bike-desk`](../js-app/@root.md) · exact · package `postgres`, and 3 relations of parts inside · [`package.json:10`](../../../package.json#L10)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  js_app___Aroot("Next.js app bike-desk · website")
  js_app___Aroot --> data_store__database_postgresql
  classDef this stroke-width:3px
```
