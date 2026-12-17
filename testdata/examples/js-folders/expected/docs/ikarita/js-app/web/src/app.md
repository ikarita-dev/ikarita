---
type: Part
title: "folder web/src/app"
description: "Starts the shop."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [website `web`](../../web.md) › [folder `web/src`](../src.md) › folder `web/src/app`

# folder `web/src/app`

- Kind: folder
- Code: [`web/src/app/index.ts`](../../../../../web/src/app/index.ts)

## What it does

> Starts the shop.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 3 parts inside, 0 related parts outside and 2 relations.

```mermaid
flowchart TB
  subgraph js_app__web__src__app ["folder app"]
    js_app__web__src__app__cart_T2ets["TypeScript file cart.ts"]
    js_app__web__src__app__index_T2ets["TypeScript file index.ts"]
    js_app__web__src__app___T5bslug_T5d["folder [slug]"]
  end
  js_app__web__src__app__index_T2ets --> js_app__web__src__app__cart_T2ets
  js_app__web__src__app___T5bslug_T5d --> js_app__web__src__app__index_T2ets
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `web/src/app/[slug]`](app/~5bslug~5d.md) · No description in the code. · uses 1, used by 0

### Row 2

- [TypeScript file `web/src/app/cart.ts`](app/cart~2ets.md) · No description in the code. · uses 0, used by 1
- [TypeScript file `web/src/app/index.ts`](app/index~2ets.md) · Starts the shop. · uses 1, used by 1
