---
type: Part
title: "library c"
description: "An App with a driver of PostgreSQL."
x-ikarita-format: "1"
---

[Map](../README.md) › library `c`

# library `c`

- Kind: library
- Code: [`c/package.json`](../../../c/package.json)
- Tags: `pg`

## What it does

The `description` in `package.json`: An App with a driver of PostgreSQL.

The doc comment:

> Reads the stock.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `pg`, and 1 relation of a part inside · [`c/package.json:1`](../../../c/package.json#L1)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  js_app__c("library c"):::this
  js_app__c --> data_store__database_postgresql
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  subgraph js_app__c ["library c"]
    js_app__c__src["folder src"]
  end
  js_app__c__src --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `c/src`](c/src.md) · Reads the stock. · uses 1, used by 0
