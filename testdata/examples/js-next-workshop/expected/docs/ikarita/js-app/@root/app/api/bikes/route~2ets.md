---
type: Part
title: "TypeScript file app/api/bikes/route.ts"
description: "The bikes that match a text, for the search."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Next.js app `bike-workshop`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/api`](../../api.md) › [folder `app/api/bikes`](../bikes.md) › TypeScript file `app/api/bikes/route.ts`

# TypeScript file `app/api/bikes/route.ts`

- Kind: TypeScript file
- Code: [`app/api/bikes/route.ts`](../../../../../../../app/api/bikes/route.ts)

## What it does

> The bikes that match a text, for the search.

## Entry points and pages

- REST `GET /api/bikes` · [`app/api/bikes/route.ts:4`](../../../../../../../app/api/bikes/route.ts#L4)

## Uses

- [folder `db`](../../../db.md) · exact · 1 relation of a part inside · [`app/api/bikes/route.ts:2`](../../../../../../../app/api/bikes/route.ts#L2)

## Used by

- [folder `components`](../../../components.md) · exact · 1 relation of a part inside · [`components/bike-search.tsx:11`](../../../../../../../components/bike-search.tsx#L11)

## Addresses to check

- `/api/bikes`, `/bikes`

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__api__bikes__route_T2ets["TypeScript file route.ts"]:::this
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__app__api__bikes__route_T2ets --> js_app___Aroot__db
  js_app___Aroot__components --> js_app___Aroot__app__api__bikes__route_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
