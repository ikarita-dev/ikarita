---
type: Part
title: "folder app/api/payments"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Next.js app `bike-workshop`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/api`](../api.md) › folder `app/api/payments`

# folder `app/api/payments`

- Kind: folder
- Code: [`app/api/payments/route.ts`](../../../../../../app/api/payments/route.ts)

## What it does

No description yet.

## Entry points and pages

- REST `POST /api/payments` · [TypeScript file `app/api/payments/route.ts`](payments/route~2ets.md) · [`app/api/payments/route.ts:5`](../../../../../../app/api/payments/route.ts#L5)

## Uses

- [folder `db`](../../db.md) · exact · 1 relation of a part inside · [`app/api/payments/route.ts:2`](../../../../../../app/api/payments/route.ts#L2)
- [folder `lib`](../../lib.md) · exact · 1 relation of a part inside · [`app/api/payments/route.ts:3`](../../../../../../app/api/payments/route.ts#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__api__payments["folder payments"]:::this
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__app__api__payments --> js_app___Aroot__db
  js_app___Aroot__app__api__payments --> js_app___Aroot__lib
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__lib["folder lib"]:::outside
  subgraph js_app___Aroot__app__api__payments ["folder payments"]
    js_app___Aroot__app__api__payments__route_T2ets["TypeScript file route.ts"]
  end
  js_app___Aroot__app__api__payments__route_T2ets --> js_app___Aroot__db
  js_app___Aroot__app__api__payments__route_T2ets --> js_app___Aroot__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/api/payments/route.ts`](payments/route~2ets.md) · The message of the payment service: an invoice is paid. · uses 2, used by 0
