---
type: Part
title: "folder app/components"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Nuxt app `orders`](../../@root.md) › [folder `app`](../app.md) › folder `app/components`

# folder `app/components`

- Kind: folder
- Code: [`app/components/OrderLines.vue`](../../../../../app/components/OrderLines.vue)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `app/pages`](pages.md) · exact · 1 relation of a part inside · [`app/pages/orders/[id].vue:5`](../../../../../app/pages/orders/%5Bid%5D.vue#L5)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__components["folder components"]:::this
  js_app___Aroot__app__pages["folder pages"]
  js_app___Aroot__app__pages --> js_app___Aroot__app__components
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot__app__pages["folder pages"]:::outside
  subgraph js_app___Aroot__app__components ["folder components"]
    js_app___Aroot__app__components___Po_Prder_Pl_Pines_T2evue["Vue component OrderLines.vue"]
  end
  js_app___Aroot__app__pages --> js_app___Aroot__app__components___Po_Prder_Pl_Pines_T2evue
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Vue component `app/components/OrderLines.vue`](components/+o+rder+l+ines~2evue.md) · No description in the code. · uses 0, used by 1
