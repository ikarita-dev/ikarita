---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- JavaScript and TypeScript files that the map reads only in part
  - [`src/half.ts`](../../src/half.ts)
  - [`src/new.ts`](../../src/new.ts)
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- entry points of frameworks with no pattern
- files too large or too deeply nested to read
  - [`src/latin.js`](../../src/latin.js)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

9 of 9 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Node.js program `shop`](js-app/@root.md) · [`package.json`](../../package.json)
- [TypeScript file `src/a.ts`](js-app/@root/src/a~2ets.md) · [`src/a.ts`](../../src/a.ts)
- [TypeScript file `src/b.ts`](js-app/@root/src/b~2ets.md) · [`src/b.ts`](../../src/b.ts)
- [TypeScript file `src/c.ts`](js-app/@root/src/c~2ets.md) · [`src/c.ts`](../../src/c.ts)
- [JavaScript file `src/flow.js`](js-app/@root/src/flow~2ejs.md) · [`src/flow.js`](../../src/flow.js)
- [TypeScript file `src/half.ts`](js-app/@root/src/half~2ets.md) · [`src/half.ts`](../../src/half.ts)
- [JavaScript file `src/latin.js`](js-app/@root/src/latin~2ejs.md) · [`src/latin.js`](../../src/latin.js)
- [TypeScript file `src/new.ts`](js-app/@root/src/new~2ets.md) · [`src/new.ts`](../../src/new.ts)
- [folder `src`](js-app/@root/src.md) · [`src/a.ts`](../../src/a.ts)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  js_app___Aroot("Node.js program shop")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Node.js program `shop`](js-app/@root.md) · No description yet. · uses 0, used by 0
