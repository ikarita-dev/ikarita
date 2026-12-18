---
type: Part
title: "folder app/pages"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Nuxt app `orders`](../../@root.md) › [folder `app`](../app.md) › folder `app/pages`

# folder `app/pages`

- Kind: folder
- Code: [`app/pages/(admin)/settings.vue`](../../../../../app/pages/%28admin%29/settings.vue)

## What it does

No description in the code.

## Entry points and pages

- Page `/` · [Vue component `app/pages/index.vue`](pages/index~2evue.md) · [`app/pages/index.vue`](../../../../../app/pages/index.vue)
- Page `/[...slug]` · [Vue component `app/pages/[...slug].vue`](pages/~5b~2e~2e~2eslug~5d~2evue.md) · [`app/pages/[...slug].vue`](../../../../../app/pages/%5B...slug%5D.vue)
- Page `/orders/[id]` · [Vue component `app/pages/orders/[id].vue`](pages/orders/~5bid~5d~2evue.md) · [`app/pages/orders/[id].vue`](../../../../../app/pages/orders/%5Bid%5D.vue)
- Page `/settings` · [Vue component `app/pages/(admin)/settings.vue`](pages/~28admin~29/settings~2evue.md) · [`app/pages/(admin)/settings.vue`](../../../../../app/pages/%28admin%29/settings.vue)

## Uses

- [folder `app/components`](components.md) · exact · 1 relation of a part inside · [`app/pages/orders/[id].vue:5`](../../../../../app/pages/orders/%5Bid%5D.vue#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__components["folder components"]
  js_app___Aroot__app__pages["folder pages"]:::this
  js_app___Aroot__app__pages --> js_app___Aroot__app__components
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot__app__components["folder components"]:::outside
  subgraph js_app___Aroot__app__pages ["folder pages"]
    js_app___Aroot__app__pages___T5b_T2e_T2e_T2eslug_T5d_T2evue["Vue component [...slug].vue"]
    js_app___Aroot__app__pages__index_T2evue["Vue component index.vue"]
    js_app___Aroot__app__pages___T28admin_T29["folder (admin)"]
    js_app___Aroot__app__pages__orders["folder orders"]
  end
  js_app___Aroot__app__pages__orders --> js_app___Aroot__app__components
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Vue component `app/pages/[...slug].vue`](pages/~5b~2e~2e~2eslug~5d~2evue.md) · No description in the code. · uses 0, used by 0
- [Vue component `app/pages/index.vue`](pages/index~2evue.md) · No description in the code. · uses 0, used by 0
- [folder `app/pages/(admin)`](pages/~28admin~29.md) · No description in the code. · uses 0, used by 0
- [folder `app/pages/orders`](pages/orders.md) · No description in the code. · uses 1, used by 0
