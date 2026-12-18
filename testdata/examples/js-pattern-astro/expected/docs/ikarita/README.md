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
- calls over the network with no fixed address or path in the code
- calls through a trait
- entry points of frameworks with no pattern
- imports in Vue, Svelte and Astro files
- outside services and databases that no package of the catalog names
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write

## Languages that the map cannot read

- Astro: 2 files

## Descriptions

5 of 6 parts have no description in the code.

The description of a part is its doc comment in the code.

- [TypeScript file `src/pages/api/search.ts`](js-app/@root/src/pages/api/search~2ets.md) · [`src/pages/api/search.ts`](../../src/pages/api/search.ts)
- [TypeScript file `src/pages/feed.xml.ts`](js-app/@root/src/pages/feed~2exml~2ets.md) · [`src/pages/feed.xml.ts`](../../src/pages/feed.xml.ts)
- [folder `src`](js-app/@root/src.md) · [`src/pages/api/search.ts`](../../src/pages/api/search.ts)
- [folder `src/pages`](js-app/@root/src/pages.md) · [`src/pages/api/search.ts`](../../src/pages/api/search.ts)
- [folder `src/pages/api`](js-app/@root/src/pages/api.md) · [`src/pages/api/search.ts`](../../src/pages/api/search.ts)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  js_app___Aroot("Astro website blog")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Astro website `blog`](js-app/@root.md) · The blog on Astro. · uses 0, used by 0
