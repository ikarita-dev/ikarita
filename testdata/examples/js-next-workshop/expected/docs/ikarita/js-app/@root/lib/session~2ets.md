---
type: Part
title: "TypeScript file lib/session.ts"
description: "The session of a mechanic."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `bike-workshop`](../../@root.md) › [folder `lib`](../lib.md) › TypeScript file `lib/session.ts`

# TypeScript file `lib/session.ts`

- Kind: TypeScript file
- Code: [`lib/session.ts`](../../../../../lib/session.ts)

## What it does

> The session of a mechanic.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · package `postgres` · [`lib/session.ts:8`](../../../../../lib/session.ts#L8)
- [folder `db`](../db.md) · exact · 2 relations of parts inside · [`lib/session.ts:4`](../../../../../lib/session.ts#L4)

## Used by

- [folder `app`](../app.md) · exact · 1 relation of a part inside · [`app/login/actions.ts:5`](../../../../../app/login/actions.ts#L5)

## Addresses to check

- `/login`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__lib__session_T2ets["TypeScript file session.ts"]:::this
  js_app___Aroot__app["folder app"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__lib__session_T2ets --> data_store__database_postgresql
  js_app___Aroot__lib__session_T2ets --> js_app___Aroot__db
  js_app___Aroot__app --> js_app___Aroot__lib__session_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
