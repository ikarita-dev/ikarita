---
type: Part
title: "Next.js app bike-desk"
description: "The bikes and the repairs of a small workshop."
x-ikarita-format: "1"
---

[Map](../README.md) › Next.js app `bike-desk`

# Next.js app `bike-desk`

- Kind: Next.js app
- Output: website
- Code: [`package.json`](../../../package.json)
- Tags: `drizzle-orm`, `next`, `postgres`, `react`

## What it does

The `description` in `package.json`: The bikes and the repairs of a small workshop.

## Entry points and pages

- Page `/` · [TypeScript file `app/page.tsx`](@root/app/page~2etsx.md) · [`app/page.tsx`](../../../app/page.tsx)
- Page `/bikes` · [TypeScript file `app/bikes/page.tsx`](@root/app/bikes/page~2etsx.md) · [`app/bikes/page.tsx`](../../../app/bikes/page.tsx)
- Page `/repairs/new` · [TypeScript file `app/repairs/new/page.tsx`](@root/app/repairs/new/page~2etsx.md) · [`app/repairs/new/page.tsx`](../../../app/repairs/new/page.tsx)

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `postgres`, and 3 relations of parts inside · [`package.json:10`](../../../package.json#L10)
- [library `packages/money`](packages-money.md) · exact · package dependency, and 1 relation of a part inside · [`package.json:7`](../../../package.json#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  js_app___Aroot("Next.js app bike-desk · website"):::this
  js_app__packages_money("library packages/money")
  js_app___Aroot --> data_store__database_postgresql
  js_app___Aroot --> js_app__packages_money
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app__packages_money("library packages/money"):::outside
  subgraph js_app___Aroot ["Next.js app bike-desk · website"]
    js_app___Aroot__app["folder app"]
    js_app___Aroot__db["folder db"]
  end
  js_app___Aroot__app --> js_app__packages_money
  js_app___Aroot__app --> js_app___Aroot__db
  js_app___Aroot__db --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app`](@root/app.md) · Folder. · uses 2, used by 0

### Row 2

- [folder `db`](@root/db.md) · No description yet. · uses 1, used by 1
