---
type: Part
title: "folder packages/a/lib"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [library `packages/a`](../packages-a.md) › folder `packages/a/lib`

# folder `packages/a/lib`

- Kind: folder
- Code: [`packages/a/lib/main.js`](../../../../packages/a/lib/main.js)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [Node.js program `shop`](../@root.md) · exact · 2 relations of parts inside · [`src/main.ts:2`](../../../../src/main.ts#L2)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot("Node.js program shop · binary"):::outside
  js_app__packages_a__lib["folder lib"]:::this
  js_app___Aroot --> js_app__packages_a__lib
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This level has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  js_app___Aroot("Node.js program shop · binary"):::outside
  subgraph js_app__packages_a__lib ["folder lib"]
    js_app__packages_a__lib__main_T2ejs["JavaScript file main.js"]
    js_app__packages_a__lib__more_T2ejs["JavaScript file more.js"]
  end
  js_app___Aroot --> js_app__packages_a__lib__main_T2ejs
  js_app___Aroot --> js_app__packages_a__lib__more_T2ejs
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `packages/a/lib/main.js`](lib/main~2ejs.md) · No description in the code. · uses 0, used by 1
- [JavaScript file `packages/a/lib/more.js`](lib/more~2ejs.md) · No description in the code. · uses 0, used by 1
