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

8 of 12 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Astro component `src/pages/_draft.astro`](js-app/@root/src/pages/_draft~2eastro.md) · [`src/pages/_draft.astro`](../../src/pages/_draft.astro)
- [TypeScript file `src/pages/api/search.ts`](js-app/@root/src/pages/api/search~2ets.md) · [`src/pages/api/search.ts`](../../src/pages/api/search.ts)
- [TypeScript file `src/pages/feed.xml.ts`](js-app/@root/src/pages/feed~2exml~2ets.md) · [`src/pages/feed.xml.ts`](../../src/pages/feed.xml.ts)
- [folder `src`](js-app/@root/src.md) · [`src/layouts/Base.astro`](../../src/layouts/Base.astro)
- [folder `src/layouts`](js-app/@root/src/layouts.md) · [`src/layouts/Base.astro`](../../src/layouts/Base.astro)
- [folder `src/pages`](js-app/@root/src/pages.md) · [`src/pages/_draft.astro`](../../src/pages/_draft.astro)
- [folder `src/pages/api`](js-app/@root/src/pages/api.md) · [`src/pages/api/search.ts`](../../src/pages/api/search.ts)
- [folder `src/scripts`](js-app/@root/src/scripts.md) · [`src/scripts/menu.ts`](../../src/scripts/menu.ts)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  js_app___Aroot("Astro website blog-components")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Astro website `blog-components`](js-app/@root.md) · The blog on Astro. · uses 0, used by 0
