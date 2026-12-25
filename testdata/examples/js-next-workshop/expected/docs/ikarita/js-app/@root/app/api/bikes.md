---
type: Part
title: "folder app/api/bikes"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Next.js app `bike-workshop`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/api`](../api.md) › folder `app/api/bikes`

# folder `app/api/bikes`

- Kind: folder
- Code: [`app/api/bikes/route.ts`](../../../../../../app/api/bikes/route.ts)

## What it does

No description yet.

## Entry points and pages

- REST `GET /api/bikes` · [TypeScript file `app/api/bikes/route.ts`](bikes/route~2ets.md) · [`app/api/bikes/route.ts:4`](../../../../../../app/api/bikes/route.ts#L4)

## Uses

- [folder `db`](../../db.md) · exact · 1 relation of a part inside · [`app/api/bikes/route.ts:2`](../../../../../../app/api/bikes/route.ts#L2)

## Used by

- [folder `components`](../../components.md) · approximate · 1 relation of a part inside · [`components/bike-search.tsx:11`](../../../../../../components/bike-search.tsx#L11)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__api__bikes["folder bikes"]:::this
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__app__api__bikes --> js_app___Aroot__db
  js_app___Aroot__components -.-> js_app___Aroot__app__api__bikes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  subgraph js_app___Aroot__app__api__bikes ["folder bikes"]
    js_app___Aroot__app__api__bikes__route_T2ets["TypeScript file route.ts"]
  end
  js_app___Aroot__app__api__bikes__route_T2ets --> js_app___Aroot__db
  js_app___Aroot__components -.-> js_app___Aroot__app__api__bikes__route_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/api/bikes/route.ts`](bikes/route~2ets.md) · The bikes that match a text, for the search. · uses 1, used by 1
