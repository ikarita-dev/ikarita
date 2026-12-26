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

13 of 14 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Svelte component `src/routes/(app)/settings/+page.svelte`](js-app/@root/src/routes/~28app~29/settings/~2bpage~2esvelte.md) · [`src/routes/(app)/settings/+page.svelte`](../../src/routes/%28app%29/settings/+page.svelte)
- [Svelte component `src/routes/+layout.svelte`](js-app/@root/src/routes/~2blayout~2esvelte.md) · [`src/routes/+layout.svelte`](../../src/routes/+layout.svelte)
- [Svelte component `src/routes/+page.svelte`](js-app/@root/src/routes/~2bpage~2esvelte.md) · [`src/routes/+page.svelte`](../../src/routes/+page.svelte)
- [TypeScript file `src/routes/api/items/+server.ts`](js-app/@root/src/routes/api/items/~2bserver~2ets.md) · [`src/routes/api/items/+server.ts`](../../src/routes/api/items/+server.ts)
- [Svelte component `src/routes/items/[id=int]/+page.svelte`](js-app/@root/src/routes/items/~5bid~3dint~5d/~2bpage~2esvelte.md) · [`src/routes/items/[id=int]/+page.svelte`](../../src/routes/items/%5Bid%3Dint%5D/+page.svelte)
- [folder `src`](js-app/@root/src.md) · [`src/routes/(app)/settings/+page.svelte`](../../src/routes/%28app%29/settings/+page.svelte)
- [folder `src/routes`](js-app/@root/src/routes.md) · [`src/routes/(app)/settings/+page.svelte`](../../src/routes/%28app%29/settings/+page.svelte)
- [folder `src/routes/(app)`](js-app/@root/src/routes/~28app~29.md) · [`src/routes/(app)/settings/+page.svelte`](../../src/routes/%28app%29/settings/+page.svelte)
- [folder `src/routes/(app)/settings`](js-app/@root/src/routes/~28app~29/settings.md) · [`src/routes/(app)/settings/+page.svelte`](../../src/routes/%28app%29/settings/+page.svelte)
- [folder `src/routes/api`](js-app/@root/src/routes/api.md) · [`src/routes/api/items/+server.ts`](../../src/routes/api/items/+server.ts)
- [folder `src/routes/api/items`](js-app/@root/src/routes/api/items.md) · [`src/routes/api/items/+server.ts`](../../src/routes/api/items/+server.ts)
- [folder `src/routes/items`](js-app/@root/src/routes/items.md) · [`src/routes/items/[id=int]/+page.svelte`](../../src/routes/items/%5Bid%3Dint%5D/+page.svelte)
- [folder `src/routes/items/[id=int]`](js-app/@root/src/routes/items/~5bid~3dint~5d.md) · [`src/routes/items/[id=int]/+page.svelte`](../../src/routes/items/%5Bid%3Dint%5D/+page.svelte)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  js_app___Aroot("SvelteKit app store · website")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [SvelteKit app `store`](js-app/@root.md) · website · The store on SvelteKit. · uses 0, used by 0
