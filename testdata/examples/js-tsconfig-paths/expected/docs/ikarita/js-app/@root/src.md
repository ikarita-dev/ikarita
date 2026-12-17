---
type: Part
title: "folder src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Node.js program `shop`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/cart.ts`](../../../../src/cart.ts)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 4 parts inside, 0 related parts outside and 3 relations.

```mermaid
flowchart TB
  subgraph js_app___Aroot__src ["folder src"]
    js_app___Aroot__src__cart_T2ets["TypeScript file cart.ts"]
    js_app___Aroot__src__main_T2ets["TypeScript file main.ts"]
    js_app___Aroot__src__money_T2ets["TypeScript file money.ts"]
    js_app___Aroot__src__ui_T2dkit["folder ui-kit"]
  end
  js_app___Aroot__src__main_T2ets --> js_app___Aroot__src__cart_T2ets
  js_app___Aroot__src__main_T2ets --> js_app___Aroot__src__money_T2ets
  js_app___Aroot__src__main_T2ets --> js_app___Aroot__src__ui_T2dkit
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `src/main.ts`](src/main~2ets.md) · No description in the code. · uses 3, used by 0

### Row 2

- [TypeScript file `src/cart.ts`](src/cart~2ets.md) · No description in the code. · uses 0, used by 1
- [TypeScript file `src/money.ts`](src/money~2ets.md) · No description in the code. · uses 0, used by 1
- [folder `src/ui-kit`](src/ui~2dkit.md) · No description in the code. · uses 0, used by 1
