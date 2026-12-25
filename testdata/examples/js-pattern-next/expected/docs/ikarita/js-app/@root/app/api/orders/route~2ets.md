---
type: Part
title: "TypeScript file app/api/orders/route.ts"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Next.js app `shop`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/api`](../../api.md) › [folder `app/api/orders`](../orders.md) › TypeScript file `app/api/orders/route.ts`

# TypeScript file `app/api/orders/route.ts`

- Kind: TypeScript file
- Code: [`app/api/orders/route.ts`](../../../../../../../app/api/orders/route.ts)

## What it does

No description yet.

## Entry points and pages

- REST `GET /api/orders` · [`app/api/orders/route.ts:1`](../../../../../../../app/api/orders/route.ts#L1)
- REST `POST /api/orders` · [`app/api/orders/route.ts:5`](../../../../../../../app/api/orders/route.ts#L5)

## Uses

None.

## Used by

- [folder `components`](../../../components.md) · exact · 1 relation of a part inside · [`components/Form.tsx:5`](../../../../../../../components/Form.tsx#L5)
- [Vercel cron job `/api/orders`](../../../../../job/vercel-cron-~2fapi~2forders.md) · exact · runs `/api/orders` · [`vercel.json:3`](../../../../../../../vercel.json#L3)

## Addresses to check

- `/api/orders`, approximate: `/`

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__api__orders__route_T2ets["TypeScript file route.ts"]:::this
  js_app___Aroot__components["folder components"]:::outside
  job__vercel_cron__T2fapi_T2forders>"Vercel cron job /api/orders"]:::outside
  js_app___Aroot__components --> js_app___Aroot__app__api__orders__route_T2ets
  job__vercel_cron__T2fapi_T2forders --> js_app___Aroot__app__api__orders__route_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
