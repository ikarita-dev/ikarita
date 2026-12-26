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
  - [`src/main.ts:4`](../../src/main.ts#L4)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

11 of 11 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Node.js program `shop`](js-app/@root.md) · [`package.json`](../../package.json)
- [JavaScript file `old/a.js`](js-app/@root/old/a~2ejs.md) · [`old/a.js`](../../old/a.js)
- [JavaScript file `old/deep/b.js`](js-app/@root/old/deep/b~2ejs.md) · [`old/deep/b.js`](../../old/deep/b.js)
- [TypeScript file `src/cart.ts`](js-app/@root/src/cart~2ets.md) · [`src/cart.ts`](../../src/cart.ts)
- [TypeScript file `src/main.ts`](js-app/@root/src/main~2ets.md) · [`src/main.ts`](../../src/main.ts)
- [TypeScript file `src/money.ts`](js-app/@root/src/money~2ets.md) · [`src/money.ts`](../../src/money.ts)
- [TypeScript file `src/ui-kit/Button.tsx`](js-app/@root/src/ui~2dkit/+b+utton~2etsx.md) · [`src/ui-kit/Button.tsx`](../../src/ui-kit/Button.tsx)
- [folder `old`](js-app/@root/old.md) · [`old/a.js`](../../old/a.js)
- [folder `old/deep`](js-app/@root/old/deep.md) · [`old/deep/b.js`](../../old/deep/b.js)
- [folder `src`](js-app/@root/src.md) · [`src/cart.ts`](../../src/cart.ts)
- [folder `src/ui-kit`](js-app/@root/src/ui~2dkit.md) · [`src/ui-kit/Button.tsx`](../../src/ui-kit/Button.tsx)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  js_app___Aroot("Node.js program shop")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Node.js program `shop`](js-app/@root.md) · No description yet. · uses 0, used by 0
