---
type: Part
title: "folder lib"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [JavaScript program `.`](../@root.md) › folder `lib`

# folder `lib`

- Kind: folder
- Code: [`lib/read.js`](../../../../lib/read.js)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [JavaScript file `server.js`](server~2ejs.md) · exact · 1 relation of a part inside · [`server.js:1`](../../../../server.js#L1)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__server_T2ejs["JavaScript file server.js"]
  js_app___Aroot__lib["folder lib"]:::this
  js_app___Aroot__server_T2ejs --> js_app___Aroot__lib
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot__server_T2ejs["JavaScript file server.js"]:::outside
  subgraph js_app___Aroot__lib ["folder lib"]
    js_app___Aroot__lib__read_T2ejs["JavaScript file read.js"]
  end
  js_app___Aroot__server_T2ejs --> js_app___Aroot__lib__read_T2ejs
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `lib/read.js`](lib/read~2ejs.md) · No description in the code. · uses 0, used by 1
