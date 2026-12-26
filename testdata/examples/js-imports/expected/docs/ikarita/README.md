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

- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- entry points of frameworks with no pattern
- imports of a file that the repository does not hold
  - [`src/a.ts:10`](../../src/a.ts#L10)
- imports of a name that no package.json declares
  - [`src/a.ts:11`](../../src/a.ts#L11)
- imports that leave the repository
  - [`src/a.ts:12`](../../src/a.ts#L12)
- imports whose module is not a fixed text
  - [`src/a.ts:13`](../../src/a.ts#L13)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

10 of 10 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Node.js program `shop`](js-app/@root.md) · [`package.json`](../../package.json)
- [TypeScript file `src/a.ts`](js-app/@root/src/a~2ets.md) · [`src/a.ts`](../../src/a.ts)
- [TypeScript file `src/b.ts`](js-app/@root/src/b~2ets.md) · [`src/b.ts`](../../src/b.ts)
- [TypeScript file `src/c/index.ts`](js-app/@root/src/c/index~2ets.md) · [`src/c/index.ts`](../../src/c/index.ts)
- [TypeScript file `src/d.tsx`](js-app/@root/src/d~2etsx.md) · [`src/d.tsx`](../../src/d.tsx)
- [TypeScript file `src/e.ts`](js-app/@root/src/e~2ets.md) · [`src/e.ts`](../../src/e.ts)
- [JavaScript file `src/f.cjs`](js-app/@root/src/f~2ecjs.md) · [`src/f.cjs`](../../src/f.cjs)
- [TypeScript file `src/g.ts`](js-app/@root/src/g~2ets.md) · [`src/g.ts`](../../src/g.ts)
- [folder `src`](js-app/@root/src.md) · [`src/a.ts`](../../src/a.ts)
- [folder `src/c`](js-app/@root/src/c.md) · [`src/c/index.ts`](../../src/c/index.ts)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  js_app___Aroot("Node.js program shop")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Node.js program `shop`](js-app/@root.md) · No description yet. · uses 0, used by 0
