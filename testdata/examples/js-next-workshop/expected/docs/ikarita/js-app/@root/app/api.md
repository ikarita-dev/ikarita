---
type: Part
title: "folder app/api"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `bike-workshop`](../../@root.md) › [folder `app`](../app.md) › folder `app/api`

# folder `app/api`

- Kind: folder
- Code: [`app/api/bikes/route.ts`](../../../../../app/api/bikes/route.ts)

## What it does

No description yet.

## Entry points and pages

- REST `GET /api/bikes` · [TypeScript file `app/api/bikes/route.ts`](api/bikes/route~2ets.md) · [`app/api/bikes/route.ts:4`](../../../../../app/api/bikes/route.ts#L4)
- REST `POST /api/payments` · [TypeScript file `app/api/payments/route.ts`](api/payments/route~2ets.md) · [`app/api/payments/route.ts:5`](../../../../../app/api/payments/route.ts#L5)

## Uses

- [folder `db`](../db.md) · exact · 2 relations of parts inside · [`app/api/bikes/route.ts:2`](../../../../../app/api/bikes/route.ts#L2)
- [folder `lib`](../lib.md) · exact · 1 relation of a part inside · [`app/api/payments/route.ts:3`](../../../../../app/api/payments/route.ts#L3)

## Used by

- [folder `components`](../components.md) · approximate · 1 relation of a part inside · [`components/bike-search.tsx:11`](../../../../../components/bike-search.tsx#L11)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__api["folder api"]:::this
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__app__api --> js_app___Aroot__db
  js_app___Aroot__app__api --> js_app___Aroot__lib
  js_app___Aroot__components -.-> js_app___Aroot__app__api
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 3 related parts outside and 4 relations.

```mermaid
flowchart TB
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__lib["folder lib"]:::outside
  subgraph js_app___Aroot__app__api ["folder api"]
    js_app___Aroot__app__api__bikes["folder bikes"]
    js_app___Aroot__app__api__payments["folder payments"]
  end
  js_app___Aroot__app__api__bikes --> js_app___Aroot__db
  js_app___Aroot__app__api__payments --> js_app___Aroot__db
  js_app___Aroot__app__api__payments --> js_app___Aroot__lib
  js_app___Aroot__components -.-> js_app___Aroot__app__api__bikes
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app/api/bikes`](api/bikes.md) · No description yet. · uses 1, used by 1
- [folder `app/api/payments`](api/payments.md) · No description yet. · uses 2, used by 0
