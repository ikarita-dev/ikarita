---
type: Part
title: "library a"
description: "An App with one Prisma schema."
x-ikarita-format: "1"
---

[Map](../README.md) › library `a`

# library `a`

- Kind: library
- Code: [`a/package.json`](../../../a/package.json)
- Tags: `@prisma/client`

## What it does

The `description` in `package.json`: An App with one Prisma schema.

The doc comment:

> Reads the orders.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `@prisma/client`, and 1 relation of a part inside · [`a/package.json:1`](../../../a/package.json#L1)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  js_app__a("library a"):::this
  js_app__a --> data_store__database_postgresql
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  subgraph js_app__a ["library a"]
    js_app__a__src["folder src"]
  end
  js_app__a__src --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `a/src`](a/src.md) · Reads the orders. · uses 1, used by 0
