---
type: Part
title: "folder src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Node.js program `shop`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/a.ts`](../../../../src/a.ts)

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

This level has 6 parts inside, 0 related parts outside and 2 relations.

```mermaid
flowchart TB
  subgraph js_app___Aroot__src ["folder src"]
    js_app___Aroot__src__a_T2ets["TypeScript file a.ts"]
    js_app___Aroot__src__b_T2ets["TypeScript file b.ts"]
    js_app___Aroot__src__c_T2ets["TypeScript file c.ts"]
    js_app___Aroot__src__d_T2etsx["TypeScript file d.tsx"]
    js_app___Aroot__src__e_T2ejs["JavaScript file e.js"]
    js_app___Aroot__src__f_T2ets["TypeScript file f.ts"]
  end
  js_app___Aroot__src__a_T2ets --> js_app___Aroot__src__b_T2ets
  js_app___Aroot__src__e_T2ejs --> js_app___Aroot__src__c_T2ets
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `src/a.ts`](src/a~2ets.md) · Reads the cart. · uses 1, used by 0
- [TypeScript file `src/d.tsx`](src/d~2etsx.md) · The form of an order. · uses 0, used by 0
- [JavaScript file `src/e.js`](src/e~2ejs.md) · Prints a list. · uses 1, used by 0
- [TypeScript file `src/f.ts`](src/f~2ets.md) · Keeps the prices. · uses 0, used by 0

### Row 2

- [TypeScript file `src/b.ts`](src/b~2ets.md) · No description in the code. · uses 0, used by 1
- [TypeScript file `src/c.ts`](src/c~2ets.md) · Adds two numbers. · uses 0, used by 1
