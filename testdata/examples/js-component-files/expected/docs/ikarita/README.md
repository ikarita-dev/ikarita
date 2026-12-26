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
- components that a template uses with no import line
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

7 of 7 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Astro website `site`](js-app/@root.md) · [`package.json`](../../package.json)
- [library `lib`](js-app/lib.md) · [`lib/package.json`](../../lib/package.json)
- [TypeScript file `lib/a.ts`](js-app/lib/a~2ets.md) · [`lib/a.ts`](../../lib/a.ts)
- [Vue component `src/Menu.vue`](js-app/@root/src/+m+enu~2evue.md) · [`src/Menu.vue`](../../src/Menu.vue)
- [Astro component `src/pages/index.astro`](js-app/@root/src/pages/index~2eastro.md) · [`src/pages/index.astro`](../../src/pages/index.astro)
- [folder `src`](js-app/@root/src.md) · [`src/Menu.vue`](../../src/Menu.vue)
- [folder `src/pages`](js-app/@root/src/pages.md) · [`src/pages/index.astro`](../../src/pages/index.astro)

## The top of the repository

The top of the repository has 2 parts and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot("Astro website site")
  js_app__lib("library lib")
  js_app__lib --> js_app___Aroot
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [library `lib`](js-app/lib.md) · No description yet. · uses 1, used by 0

### Row 2

- [Astro website `site`](js-app/@root.md) · No description yet. · uses 0, used by 1
