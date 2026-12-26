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
- imports of a package name that two packages of the repository have
  - [`src/main.ts:4`](../../src/main.ts#L4)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

12 of 12 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Node.js program `shop`](js-app/@root.md) · [`package.json`](../../package.json)
- [library `packages/a`](js-app/packages-a.md) · [`packages/a/package.json`](../../packages/a/package.json)
- [library `packages/x`](js-app/packages-x.md) · [`packages/x/package.json`](../../packages/x/package.json)
- [library `packages/y`](js-app/packages-y.md) · [`packages/y/package.json`](../../packages/y/package.json)
- [JavaScript file `packages/a/lib/main.js`](js-app/packages-a/lib/main~2ejs.md) · [`packages/a/lib/main.js`](../../packages/a/lib/main.js)
- [JavaScript file `packages/a/lib/more.js`](js-app/packages-a/lib/more~2ejs.md) · [`packages/a/lib/more.js`](../../packages/a/lib/more.js)
- [JavaScript file `packages/x/i.js`](js-app/packages-x/i~2ejs.md) · [`packages/x/i.js`](../../packages/x/i.js)
- [JavaScript file `packages/y/i.js`](js-app/packages-y/i~2ejs.md) · [`packages/y/i.js`](../../packages/y/i.js)
- [TypeScript file `src/db.ts`](js-app/@root/src/db~2ets.md) · [`src/db.ts`](../../src/db.ts)
- [TypeScript file `src/main.ts`](js-app/@root/src/main~2ets.md) · [`src/main.ts`](../../src/main.ts)
- [folder `packages/a/lib`](js-app/packages-a/lib.md) · [`packages/a/lib/main.js`](../../packages/a/lib/main.js)
- [folder `src`](js-app/@root/src.md) · [`src/db.ts`](../../src/db.ts)

## The top of the repository

The top of the repository has 4 parts and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot("Node.js program shop")
  js_app__packages_a("library packages/a")
  js_app__packages_x("library packages/x")
  js_app__packages_y("library packages/y")
  js_app___Aroot --> js_app__packages_a
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Node.js program `shop`](js-app/@root.md) · No description yet. · uses 1, used by 0
- [library `packages/x`](js-app/packages-x.md) · No description yet. · uses 0, used by 0
- [library `packages/y`](js-app/packages-y.md) · No description yet. · uses 0, used by 0

### Row 2

- [library `packages/a`](js-app/packages-a.md) · No description yet. · uses 0, used by 1
