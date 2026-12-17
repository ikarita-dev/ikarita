---
type: Part
title: "folder old/deep"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Node.js program `shop`](../../@root.md) › [folder `old`](../old.md) › folder `old/deep`

# folder `old/deep`

- Kind: folder
- Code: [`old/deep/b.js`](../../../../../old/deep/b.js)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [JavaScript file `old/a.js`](a~2ejs.md) · exact · 1 relation of a part inside · [`old/a.js:1`](../../../../../old/a.js#L1)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__old__a_T2ejs["JavaScript file a.js"]
  js_app___Aroot__old__deep["folder deep"]:::this
  js_app___Aroot__old__a_T2ejs --> js_app___Aroot__old__deep
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot__old__a_T2ejs["JavaScript file a.js"]:::outside
  subgraph js_app___Aroot__old__deep ["folder deep"]
    js_app___Aroot__old__deep__b_T2ejs["JavaScript file b.js"]
  end
  js_app___Aroot__old__a_T2ejs --> js_app___Aroot__old__deep__b_T2ejs
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `old/deep/b.js`](deep/b~2ejs.md) · No description in the code. · uses 0, used by 1
