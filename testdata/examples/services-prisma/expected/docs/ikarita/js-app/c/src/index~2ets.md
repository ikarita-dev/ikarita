---
type: Part
title: "TypeScript file c/src/index.ts"
description: "Reads the stock."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [library `c`](../../c.md) › [folder `c/src`](../src.md) › TypeScript file `c/src/index.ts`

# TypeScript file `c/src/index.ts`

- Kind: TypeScript file
- Code: [`c/src/index.ts`](../../../../../c/src/index.ts)

## What it does

> Reads the stock.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · package `pg` · [`c/src/index.ts:2`](../../../../../c/src/index.ts#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app__c__src__index_T2ets["TypeScript file index.ts"]:::this
  js_app__c__src__index_T2ets --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
