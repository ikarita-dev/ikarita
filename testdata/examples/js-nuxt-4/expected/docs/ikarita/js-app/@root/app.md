---
type: Part
title: "folder app"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Nuxt app `orders`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/app.vue`](../../../../app/app.vue)

## What it does

No description in the code.

## Entry points and pages

- Page `/` · [Vue component `app/pages/index.vue`](app/pages/index~2evue.md) · [`app/pages/index.vue`](../../../../app/pages/index.vue)
- Page `/[...slug]` · [Vue component `app/pages/[...slug].vue`](app/pages/~5b~2e~2e~2eslug~5d~2evue.md) · [`app/pages/[...slug].vue`](../../../../app/pages/%5B...slug%5D.vue)
- Page `/orders/[id]` · [Vue component `app/pages/orders/[id].vue`](app/pages/orders/~5bid~5d~2evue.md) · [`app/pages/orders/[id].vue`](../../../../app/pages/orders/%5Bid%5D.vue)
- Page `/settings` · [Vue component `app/pages/(admin)/settings.vue`](app/pages/~28admin~29/settings~2evue.md) · [`app/pages/(admin)/settings.vue`](../../../../app/pages/%28admin%29/settings.vue)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 4 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph js_app___Aroot__app ["folder app"]
    js_app___Aroot__app__app_T2evue["Vue component app.vue"]
    js_app___Aroot__app__components["folder components"]
    js_app___Aroot__app__composables["folder composables"]
    js_app___Aroot__app__pages["folder pages"]
  end
  js_app___Aroot__app__pages --> js_app___Aroot__app__components
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Vue component `app/app.vue`](app/app~2evue.md) · No description in the code. · uses 0, used by 0
- [folder `app/composables`](app/composables.md) · No description in the code. · uses 0, used by 0
- [folder `app/pages`](app/pages.md) · No description in the code. · uses 1, used by 0

### Row 2

- [folder `app/components`](app/components.md) · No description in the code. · uses 0, used by 1
