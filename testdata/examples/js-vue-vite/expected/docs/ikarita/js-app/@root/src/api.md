---
type: Part
title: "folder src/api"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Vite website `shop-front`](../../@root.md) › [folder `src`](../src.md) › folder `src/api`

# folder `src/api`

- Kind: folder
- Code: [`src/api/cart.ts`](../../../../../src/api/cart.ts)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `src/views`](views.md) · exact · 1 relation of a part inside · [`src/views/Home.vue:32`](../../../../../src/views/Home.vue#L32)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__src__api["folder api"]:::this
  js_app___Aroot__src__views["folder views"]
  js_app___Aroot__src__views --> js_app___Aroot__src__api
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot__src__views["folder views"]:::outside
  subgraph js_app___Aroot__src__api ["folder api"]
    js_app___Aroot__src__api__cart_T2ets["TypeScript file cart.ts"]
  end
  js_app___Aroot__src__views --> js_app___Aroot__src__api__cart_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `src/api/cart.ts`](api/cart~2ets.md) · The cart of the person, from the shop server. · uses 0, used by 1
