---
type: Part
title: "folder src/routes"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [SvelteKit app `store-components`](../../@root.md) › [folder `src`](../src.md) › folder `src/routes`

# folder `src/routes`

- Kind: folder
- Code: [`src/routes/(app)/settings/+page.svelte`](../../../../../src/routes/%28app%29/settings/+page.svelte)

## What it does

No description in the code.

## Entry points and pages

- REST `ANY /api/items` · [TypeScript file `src/routes/api/items/+server.ts`](routes/api/items/~2bserver~2ets.md) · [`src/routes/api/items/+server.ts:9`](../../../../../src/routes/api/items/+server.ts#L9)
- REST `GET /api/items` · [TypeScript file `src/routes/api/items/+server.ts`](routes/api/items/~2bserver~2ets.md) · [`src/routes/api/items/+server.ts:1`](../../../../../src/routes/api/items/+server.ts#L1)
- REST `POST /api/items` · [TypeScript file `src/routes/api/items/+server.ts`](routes/api/items/~2bserver~2ets.md) · [`src/routes/api/items/+server.ts:5`](../../../../../src/routes/api/items/+server.ts#L5)
- Page `/` · [Svelte component `src/routes/+page.svelte`](routes/~2bpage~2esvelte.md) · [`src/routes/+page.svelte`](../../../../../src/routes/+page.svelte)
- Page `/items/[id=int]` · [Svelte component `src/routes/items/[id=int]/+page.svelte`](routes/items/~5bid~3dint~5d/~2bpage~2esvelte.md) · [`src/routes/items/[id=int]/+page.svelte`](../../../../../src/routes/items/%5Bid%3Dint%5D/+page.svelte)
- Page `/settings` · [Svelte component `src/routes/(app)/settings/+page.svelte`](routes/~28app~29/settings/~2bpage~2esvelte.md) · [`src/routes/(app)/settings/+page.svelte`](../../../../../src/routes/%28app%29/settings/+page.svelte)

## Uses

- [folder `src/lib`](lib.md) · exact · 1 relation of a part inside · [`src/routes/+page.svelte:4`](../../../../../src/routes/+page.svelte#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__src__lib["folder lib"]
  js_app___Aroot__src__routes["folder routes"]:::this
  js_app___Aroot__src__routes --> js_app___Aroot__src__lib
  classDef this stroke-width:3px
```

## Inside

This part has 5 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  js_app___Aroot__src__lib["folder lib"]:::outside
  subgraph js_app___Aroot__src__routes ["folder routes"]
    js_app___Aroot__src__routes___T2blayout_T2esvelte["Svelte component +layout.svelte"]
    js_app___Aroot__src__routes___T2bpage_T2esvelte["Svelte component +page.svelte"]
    js_app___Aroot__src__routes___T28app_T29["folder (app)"]
    js_app___Aroot__src__routes__api["folder api"]
    js_app___Aroot__src__routes__items["folder items"]
  end
  js_app___Aroot__src__routes___T2bpage_T2esvelte --> js_app___Aroot__src__lib
  js_app___Aroot__src__routes___T2bpage_T2esvelte -.-> js_app___Aroot__src__routes__api
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Svelte component `src/routes/+layout.svelte`](routes/~2blayout~2esvelte.md) · No description in the code. · uses 0, used by 0
- [Svelte component `src/routes/+page.svelte`](routes/~2bpage~2esvelte.md) · The start page: the list of items. · uses 2, used by 0
- [folder `src/routes/(app)`](routes/~28app~29.md) · No description in the code. · uses 0, used by 0
- [folder `src/routes/items`](routes/items.md) · No description in the code. · uses 0, used by 0

### Row 2

- [folder `src/routes/api`](routes/api.md) · No description in the code. · uses 0, used by 1
