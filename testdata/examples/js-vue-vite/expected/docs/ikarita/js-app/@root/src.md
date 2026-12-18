---
type: Part
title: "folder src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Vite website `shop-front`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/App.vue`](../../../../src/App.vue)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 6 parts inside, 0 related parts outside and 6 relations.

```mermaid
flowchart TB
  subgraph js_app___Aroot__src ["folder src"]
    js_app___Aroot__src___Pa_Ppp_T2evue["Vue component App.vue"]
    js_app___Aroot__src__main_T2ets["TypeScript file main.ts"]
    js_app___Aroot__src__api["folder api"]
    js_app___Aroot__src__components["folder components"]
    js_app___Aroot__src__router["folder router"]
    js_app___Aroot__src__views["folder views"]
  end
  js_app___Aroot__src___Pa_Ppp_T2evue --> js_app___Aroot__src__components
  js_app___Aroot__src__main_T2ets --> js_app___Aroot__src___Pa_Ppp_T2evue
  js_app___Aroot__src__main_T2ets --> js_app___Aroot__src__router
  js_app___Aroot__src__router --> js_app___Aroot__src__views
  js_app___Aroot__src__views --> js_app___Aroot__src__api
  js_app___Aroot__src__views --> js_app___Aroot__src__components
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `src/main.ts`](src/main~2ets.md) · The start of the shop: it mounts the app with its router. · uses 2, used by 0

### Row 2

- [folder `src/router`](src/router.md) · The routes of the shop: each path and its view. · uses 1, used by 1

### Row 3

- [Vue component `src/App.vue`](src/+a+pp~2evue.md) · The frame of each screen: the bar and the view of the route. · uses 1, used by 1
- [folder `src/api`](src/api.md) · No description in the code. · uses 0, used by 1
- [folder `src/components`](src/components.md) · No description in the code. · uses 0, used by 2
- [folder `src/views`](src/views.md) · No description in the code. · uses 2, used by 1
