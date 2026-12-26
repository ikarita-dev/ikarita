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
- imports of a file that the map leaves out
  - [`src/main.ts:3`](../../src/main.ts#L3)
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
- [TypeScript file `scripts/plan.ts`](js-app/@root/scripts/plan~2ets.md) · [`scripts/plan.ts`](../../scripts/plan.ts)
- [TypeScript file `src/build/plan.ts`](js-app/@root/src/build/plan~2ets.md) · [`src/build/plan.ts`](../../src/build/plan.ts)
- [TypeScript file `src/main.ts`](js-app/@root/src/main~2ets.md) · [`src/main.ts`](../../src/main.ts)
- [TypeScript file `src/routes.gen.ts`](js-app/@root/src/routes~2egen~2ets.md) · [`src/routes.gen.ts`](../../src/routes.gen.ts)
- [TypeScript file `src/scripts/menu.ts`](js-app/@root/src/scripts/menu~2ets.md) · [`src/scripts/menu.ts`](../../src/scripts/menu.ts)
- [folder `scripts`](js-app/@root/scripts.md) · [`scripts/plan.ts`](../../scripts/plan.ts)
- [folder `src`](js-app/@root/src.md) · [`src/build/plan.ts`](../../src/build/plan.ts)
- [folder `src/build`](js-app/@root/src/build.md) · [`src/build/plan.ts`](../../src/build/plan.ts)
- [folder `src/scripts`](js-app/@root/src/scripts.md) · [`src/scripts/menu.ts`](../../src/scripts/menu.ts)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  js_app___Aroot("Node.js program shop")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Node.js program `shop`](js-app/@root.md) · No description yet. · uses 0, used by 0
