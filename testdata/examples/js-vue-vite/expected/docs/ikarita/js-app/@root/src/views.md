---
type: Part
title: "folder src/views"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Vite website `shop-front`](../../@root.md) › [folder `src`](../src.md) › folder `src/views`

# folder `src/views`

- Kind: folder
- Code: [`src/views/Home.vue`](../../../../../src/views/Home.vue)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [folder `src/api`](api.md) · exact · 1 relation of a part inside · [`src/views/Home.vue:32`](../../../../../src/views/Home.vue#L32)
- [folder `src/components`](components.md) · exact · 1 relation of a part inside · [`src/views/Home.vue:31`](../../../../../src/views/Home.vue#L31)

## Used by

- [folder `src/router`](router.md) · exact · 1 relation of a part inside · [`src/router/index.ts:7`](../../../../../src/router/index.ts#L7)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__src__api["folder api"]
  js_app___Aroot__src__components["folder components"]
  js_app___Aroot__src__router["folder router"]
  js_app___Aroot__src__views["folder views"]:::this
  js_app___Aroot__src__router --> js_app___Aroot__src__views
  js_app___Aroot__src__views --> js_app___Aroot__src__api
  js_app___Aroot__src__views --> js_app___Aroot__src__components
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  js_app___Aroot__src__api["folder api"]:::outside
  js_app___Aroot__src__components["folder components"]:::outside
  js_app___Aroot__src__router["folder router"]:::outside
  subgraph js_app___Aroot__src__views ["folder views"]
    js_app___Aroot__src__views___Ph_Pome_T2evue["Vue component Home.vue"]
  end
  js_app___Aroot__src__views___Ph_Pome_T2evue --> js_app___Aroot__src__api
  js_app___Aroot__src__views___Ph_Pome_T2evue --> js_app___Aroot__src__components
  js_app___Aroot__src__router --> js_app___Aroot__src__views___Ph_Pome_T2evue
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Vue component `src/views/Home.vue`](views/+h+ome~2evue.md) · No description in the code. · uses 2, used by 1
