---
type: Part
title: "folder db"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `bike-workshop`](../@root.md) › folder `db`

# folder `db`

- Kind: folder
- Code: [`db/bikes.ts`](../../../../db/bikes.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · 6 relations of parts inside · [`db/bikes.ts:6`](../../../../db/bikes.ts#L6)

## Used by

- [folder `app`](app.md) · exact · 15 relations of parts inside · [`app/api/bikes/route.ts:2`](../../../../app/api/bikes/route.ts#L2)
- [folder `lib`](lib.md) · exact · 4 relations of parts inside · [`lib/mail.ts:3`](../../../../lib/mail.ts#L3)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__app["folder app"]
  js_app___Aroot__db["folder db"]:::this
  js_app___Aroot__lib["folder lib"]
  js_app___Aroot__app --> js_app___Aroot__db
  js_app___Aroot__db --> data_store__database_postgresql
  js_app___Aroot__lib --> js_app___Aroot__db
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 6 parts inside, 3 related parts outside and 23 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `db/bikes.ts`](db/bikes~2ets.md) · The bikes with their repairs. · uses 3, used by 1
- [TypeScript file `db/customers.ts`](db/customers~2ets.md) · The customers with their bikes. · uses 3, used by 2
- [TypeScript file `db/invoices.ts`](db/invoices~2ets.md) · The invoices of the repairs. · uses 3, used by 1
- [TypeScript file `db/repairs.ts`](db/repairs~2ets.md) · The repairs, from the start to the end. · uses 3, used by 2

### Row 2

- [TypeScript file `db/client.ts`](db/client~2ets.md) · The connection to the database. · uses 2, used by 5
- [TypeScript file `db/schema.ts`](db/schema~2ets.md) · The tables of the workshop. · uses 1, used by 6
