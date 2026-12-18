---
type: Part
title: "folder app/api/orders"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Next.js app `shop`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/api`](../api.md) › folder `app/api/orders`

# folder `app/api/orders`

- Kind: folder
- Code: [`app/api/orders/route.ts`](../../../../../../app/api/orders/route.ts)

## What it does

No description in the code.

## Entry points and pages

- REST `GET /api/orders` · [TypeScript file `app/api/orders/route.ts`](orders/route~2ets.md) · [`app/api/orders/route.ts:1`](../../../../../../app/api/orders/route.ts#L1)
- REST `POST /api/orders` · [TypeScript file `app/api/orders/route.ts`](orders/route~2ets.md) · [`app/api/orders/route.ts:5`](../../../../../../app/api/orders/route.ts#L5)

## Uses

None.

## Used by

- [Vercel cron job `/api/orders`](../../../../job/vercel-cron-~2fapi~2forders.md) · exact · 1 relation of a part inside · [`vercel.json:3`](../../../../../../vercel.json#L3)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__api__orders["folder orders"]:::this
  job__vercel_cron__T2fapi_T2forders>"Vercel cron job /api/orders"]:::outside
  job__vercel_cron__T2fapi_T2forders --> js_app___Aroot__app__api__orders
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  job__vercel_cron__T2fapi_T2forders>"Vercel cron job /api/orders"]:::outside
  subgraph js_app___Aroot__app__api__orders ["folder orders"]
    js_app___Aroot__app__api__orders__route_T2ets["TypeScript file route.ts"]
  end
  job__vercel_cron__T2fapi_T2forders --> js_app___Aroot__app__api__orders__route_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/api/orders/route.ts`](orders/route~2ets.md) · No description in the code. · uses 0, used by 1
