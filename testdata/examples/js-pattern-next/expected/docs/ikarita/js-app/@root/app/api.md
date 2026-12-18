---
type: Part
title: "folder app/api"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `shop`](../../@root.md) › [folder `app`](../app.md) › folder `app/api`

# folder `app/api`

- Kind: folder
- Code: [`app/api/auth/[...all]/route.ts`](../../../../../app/api/auth/%5B...all%5D/route.ts)

## What it does

No description in the code.

## Entry points and pages

- REST `GET /api/auth/[...all]` · [TypeScript file `app/api/auth/[...all]/route.ts`](api/auth/~5b~2e~2e~2eall~5d/route~2ets.md) · [`app/api/auth/[...all]/route.ts:3`](../../../../../app/api/auth/%5B...all%5D/route.ts#L3)
- REST `GET /api/orders` · [TypeScript file `app/api/orders/route.ts`](api/orders/route~2ets.md) · [`app/api/orders/route.ts:1`](../../../../../app/api/orders/route.ts#L1)
- REST `POST /api/auth/[...all]` · [TypeScript file `app/api/auth/[...all]/route.ts`](api/auth/~5b~2e~2e~2eall~5d/route~2ets.md) · [`app/api/auth/[...all]/route.ts:3`](../../../../../app/api/auth/%5B...all%5D/route.ts#L3)
- REST `POST /api/orders` · [TypeScript file `app/api/orders/route.ts`](api/orders/route~2ets.md) · [`app/api/orders/route.ts:5`](../../../../../app/api/orders/route.ts#L5)

## Uses

- [folder `components`](../components.md) · exact · 1 relation of a part inside · [`app/api/auth/[...all]/route.ts:1`](../../../../../app/api/auth/%5B...all%5D/route.ts#L1)

## Used by

- [folder `components`](../components.md) · approximate · 1 relation of a part inside · [`components/Form.tsx:5`](../../../../../components/Form.tsx#L5)
- [Vercel cron job `/api/orders`](../../../job/vercel-cron-~2fapi~2forders.md) · exact · 1 relation of a part inside · [`vercel.json:3`](../../../../../vercel.json#L3)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__api["folder api"]:::this
  js_app___Aroot__components["folder components"]:::outside
  job__vercel_cron__T2fapi_T2forders>"Vercel cron job /api/orders"]:::outside
  js_app___Aroot__app__api --> js_app___Aroot__components
  js_app___Aroot__components -.-> js_app___Aroot__app__api
  job__vercel_cron__T2fapi_T2forders --> js_app___Aroot__app__api
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  js_app___Aroot__components["folder components"]:::outside
  job__vercel_cron__T2fapi_T2forders>"Vercel cron job /api/orders"]:::outside
  subgraph js_app___Aroot__app__api ["folder api"]
    js_app___Aroot__app__api__auth["folder auth"]
    js_app___Aroot__app__api__broken["folder broken"]
    js_app___Aroot__app__api__orders["folder orders"]
  end
  js_app___Aroot__app__api__auth --> js_app___Aroot__components
  js_app___Aroot__components -.-> js_app___Aroot__app__api__orders
  job__vercel_cron__T2fapi_T2forders --> js_app___Aroot__app__api__orders
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app/api/auth`](api/auth.md) · No description in the code. · uses 1, used by 0
- [folder `app/api/broken`](api/broken.md) · No description in the code. · uses 0, used by 0
- [folder `app/api/orders`](api/orders.md) · No description in the code. · uses 0, used by 2
