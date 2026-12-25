---
type: Part
title: "folder components"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `bike-workshop`](../@root.md) › folder `components`

# folder `components`

- Kind: folder
- Code: [`components/bike-search.tsx`](../../../../components/bike-search.tsx)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [folder `app`](app.md) · exact · 2 relations of parts inside · [`components/bike-search.tsx:11`](../../../../components/bike-search.tsx#L11)

Indirect: 5 more parts, through the parts above.

## Used by

- [folder `app`](app.md) · exact · 7 relations of parts inside · [`app/bikes/[id]/page.tsx:2`](../../../../app/bikes/%5Bid%5D/page.tsx#L2)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app["folder app"]
  js_app___Aroot__components["folder components"]:::this
  js_app___Aroot__app --> js_app___Aroot__components
  js_app___Aroot__components --> js_app___Aroot__app
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 1 related part outside and 6 relations.

```mermaid
flowchart TB
  js_app___Aroot__app["folder app"]:::outside
  subgraph js_app___Aroot__components ["folder components"]
    js_app___Aroot__components__bike_T2dsearch_T2etsx["TypeScript file bike-search.tsx"]
    js_app___Aroot__components__price_T2etsx["TypeScript file price.tsx"]
    js_app___Aroot__components__repair_T2dform_T2etsx["TypeScript file repair-form.tsx"]
    js_app___Aroot__components__repair_T2dstatus_T2etsx["TypeScript file repair-status.tsx"]
  end
  js_app___Aroot__components__bike_T2dsearch_T2etsx --> js_app___Aroot__app
  js_app___Aroot__components__repair_T2dform_T2etsx -.-> js_app___Aroot__app
  js_app___Aroot__app --> js_app___Aroot__components__bike_T2dsearch_T2etsx
  js_app___Aroot__app --> js_app___Aroot__components__price_T2etsx
  js_app___Aroot__app --> js_app___Aroot__components__repair_T2dform_T2etsx
  js_app___Aroot__app --> js_app___Aroot__components__repair_T2dstatus_T2etsx
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `components/bike-search.tsx`](components/bike~2dsearch~2etsx.md) · The list of the bikes with a search field. · uses 1, used by 1
- [TypeScript file `components/price.tsx`](components/price~2etsx.md) · No description yet. · uses 0, used by 1
- [TypeScript file `components/repair-form.tsx`](components/repair~2dform~2etsx.md) · The form of a repair: the bike and the work. · uses 1, used by 1
- [TypeScript file `components/repair-status.tsx`](components/repair~2dstatus~2etsx.md) · No description yet. · uses 0, used by 1
