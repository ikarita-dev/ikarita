---
type: Part
title: "SvelteKit app store-components"
description: "The store on SvelteKit."
x-ikarita-format: "1"
---

[Map](../README.md) › SvelteKit app `store-components`

# SvelteKit app `store-components`

- Kind: SvelteKit app
- Output: website
- Code: [`package.json`](../../../package.json)
- Tags: `svelte`, `vite`

## What it does

The `description` in `package.json`: The store on SvelteKit.

Not on the map: 2 configuration files.

## Entry points and pages

- REST `ANY /api/items` · [TypeScript file `src/routes/api/items/+server.ts`](@root/src/routes/api/items/~2bserver~2ets.md) · [`src/routes/api/items/+server.ts:9`](../../../src/routes/api/items/+server.ts#L9)
- REST `GET /api/items` · [TypeScript file `src/routes/api/items/+server.ts`](@root/src/routes/api/items/~2bserver~2ets.md) · [`src/routes/api/items/+server.ts:1`](../../../src/routes/api/items/+server.ts#L1)
- REST `POST /api/items` · [TypeScript file `src/routes/api/items/+server.ts`](@root/src/routes/api/items/~2bserver~2ets.md) · [`src/routes/api/items/+server.ts:5`](../../../src/routes/api/items/+server.ts#L5)
- Page `/` · [Svelte component `src/routes/+page.svelte`](@root/src/routes/~2bpage~2esvelte.md) · [`src/routes/+page.svelte`](../../../src/routes/+page.svelte)
- Page `/help/faq.html` · [static folder `static`](@root/static.md) · [`static/help/faq.html`](../../../static/help/faq.html)
- Page `/items/[id=int]` · [Svelte component `src/routes/items/[id=int]/+page.svelte`](@root/src/routes/items/~5bid~3dint~5d/~2bpage~2esvelte.md) · [`src/routes/items/[id=int]/+page.svelte`](../../../src/routes/items/%5Bid%3Dint%5D/+page.svelte)
- Page `/settings` · [Svelte component `src/routes/(app)/settings/+page.svelte`](@root/src/routes/~28app~29/settings/~2bpage~2esvelte.md) · [`src/routes/(app)/settings/+page.svelte`](../../../src/routes/%28app%29/settings/+page.svelte)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 2 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph js_app___Aroot ["SvelteKit app store-components · website"]
    js_app___Aroot__src["folder src"]
    js_app___Aroot__static["static folder static"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `src`](@root/src.md) · No description in the code. · uses 0, used by 0
- [static folder `static`](@root/static.md) · Static folder: files `1 .html`. · uses 0, used by 0
