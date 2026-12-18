---
type: Part
title: "folder src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [SvelteKit app `store-components`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/lib/Counter.svelte`](../../../../src/lib/Counter.svelte)

## What it does

No description in the code.

## Entry points and pages

- REST `ANY /api/items` · [TypeScript file `src/routes/api/items/+server.ts`](src/routes/api/items/~2bserver~2ets.md) · [`src/routes/api/items/+server.ts:9`](../../../../src/routes/api/items/+server.ts#L9)
- REST `GET /api/items` · [TypeScript file `src/routes/api/items/+server.ts`](src/routes/api/items/~2bserver~2ets.md) · [`src/routes/api/items/+server.ts:1`](../../../../src/routes/api/items/+server.ts#L1)
- REST `POST /api/items` · [TypeScript file `src/routes/api/items/+server.ts`](src/routes/api/items/~2bserver~2ets.md) · [`src/routes/api/items/+server.ts:5`](../../../../src/routes/api/items/+server.ts#L5)
- Page `/` · [Svelte component `src/routes/+page.svelte`](src/routes/~2bpage~2esvelte.md) · [`src/routes/+page.svelte`](../../../../src/routes/+page.svelte)
- Page `/items/[id=int]` · [Svelte component `src/routes/items/[id=int]/+page.svelte`](src/routes/items/~5bid~3dint~5d/~2bpage~2esvelte.md) · [`src/routes/items/[id=int]/+page.svelte`](../../../../src/routes/items/%5Bid%3Dint%5D/+page.svelte)
- Page `/settings` · [Svelte component `src/routes/(app)/settings/+page.svelte`](src/routes/~28app~29/settings/~2bpage~2esvelte.md) · [`src/routes/(app)/settings/+page.svelte`](../../../../src/routes/%28app%29/settings/+page.svelte)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 2 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph js_app___Aroot__src ["folder src"]
    js_app___Aroot__src__lib["folder lib"]
    js_app___Aroot__src__routes["folder routes"]
  end
  js_app___Aroot__src__routes --> js_app___Aroot__src__lib
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `src/routes`](src/routes.md) · No description in the code. · uses 1, used by 0

### Row 2

- [folder `src/lib`](src/lib.md) · No description in the code. · uses 0, used by 1
