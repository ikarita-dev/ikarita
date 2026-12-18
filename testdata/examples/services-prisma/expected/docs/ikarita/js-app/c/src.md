---
type: Part
title: "folder c/src"
description: "Reads the stock."
x-ikarita-format: "1"
---

[Map](../../README.md) › [library `c`](../c.md) › folder `c/src`

# folder `c/src`

- Kind: folder
- Code: [`c/src/index.ts`](../../../../c/src/index.ts)

## What it does

> Reads the stock.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`c/src/index.ts:2`](../../../../c/src/index.ts#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app__c__src["folder src"]:::this
  js_app__c__src --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  subgraph js_app__c__src ["folder src"]
    js_app__c__src__index_T2ets["TypeScript file index.ts"]
  end
  js_app__c__src__index_T2ets --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `c/src/index.ts`](src/index~2ets.md) · Reads the stock. · uses 1, used by 0
