---
type: Part
title: "folder src/routes/api/items"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [SvelteKit app `store-components`](../../../../@root.md) › [folder `src`](../../../src.md) › [folder `src/routes`](../../routes.md) › [folder `src/routes/api`](../api.md) › folder `src/routes/api/items`

# folder `src/routes/api/items`

- Kind: folder
- Code: [`src/routes/api/items/+server.ts`](../../../../../../../src/routes/api/items/+server.ts)

## What it does

No description in the code.

## Entry points and pages

- REST `ANY /api/items` · [TypeScript file `src/routes/api/items/+server.ts`](items/~2bserver~2ets.md) · [`src/routes/api/items/+server.ts:9`](../../../../../../../src/routes/api/items/+server.ts#L9)
- REST `GET /api/items` · [TypeScript file `src/routes/api/items/+server.ts`](items/~2bserver~2ets.md) · [`src/routes/api/items/+server.ts:1`](../../../../../../../src/routes/api/items/+server.ts#L1)
- REST `POST /api/items` · [TypeScript file `src/routes/api/items/+server.ts`](items/~2bserver~2ets.md) · [`src/routes/api/items/+server.ts:5`](../../../../../../../src/routes/api/items/+server.ts#L5)

## Uses

None.

## Used by

- [Svelte component `src/routes/+page.svelte`](../~2bpage~2esvelte.md) · approximate · 1 relation of a part inside · [`src/routes/+page.svelte:6`](../../../../../../../src/routes/+page.svelte#L6)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__src__routes___T2bpage_T2esvelte["Svelte component +page.svelte"]:::outside
  js_app___Aroot__src__routes__api__items["folder items"]:::this
  js_app___Aroot__src__routes___T2bpage_T2esvelte -.-> js_app___Aroot__src__routes__api__items
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot__src__routes___T2bpage_T2esvelte["Svelte component +page.svelte"]:::outside
  subgraph js_app___Aroot__src__routes__api__items ["folder items"]
    js_app___Aroot__src__routes__api__items___T2bserver_T2ets["TypeScript file +server.ts"]
  end
  js_app___Aroot__src__routes___T2bpage_T2esvelte -.-> js_app___Aroot__src__routes__api__items___T2bserver_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `src/routes/api/items/+server.ts`](items/~2bserver~2ets.md) · No description in the code. · uses 0, used by 1
