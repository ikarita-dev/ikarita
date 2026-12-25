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

`bike-workshop › db ›`

- [TypeScript file `db/bikes.ts`](../js-app/@root/db/bikes~2ets.md): The bikes with their repairs. Package `postgres`.
- [TypeScript file `db/client.ts`](../js-app/@root/db/client~2ets.md): The connection to the database. Package `drizzle-orm/postgres-js`, package `postgres`.
- [TypeScript file `db/customers.ts`](../js-app/@root/db/customers~2ets.md): The customers with their bikes. Package `postgres`.
- [TypeScript file `db/invoices.ts`](../js-app/@root/db/invoices~2ets.md): The invoices of the repairs. Package `postgres`.
- [TypeScript file `db/repairs.ts`](../js-app/@root/db/repairs~2ets.md): The repairs, from the start to the end. Package `postgres`.
- [TypeScript file `db/schema.ts`](../js-app/@root/db/schema~2ets.md): The tables of the workshop. Package `drizzle-orm/pg-core`.

`bike-workshop › lib ›`

- [TypeScript file `lib/payments.ts`](../js-app/@root/lib/payments~2ets.md): The payment of an invoice with Stripe. Package `postgres`.
- [TypeScript file `lib/session.ts`](../js-app/@root/lib/session~2ets.md): The session of a mechanic. Package `postgres`.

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

- [Next.js app `bike-workshop`](../js-app/@root.md) · exact · package `postgres`, and 8 relations of parts inside · [`package.json:10`](../../../package.json#L10)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  js_app___Aroot("Next.js app bike-workshop · website")
  js_app___Aroot --> data_store__database_postgresql
  classDef this stroke-width:3px
```
