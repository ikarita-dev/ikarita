---
type: Part
title: "Svelte component src/routes/+page.svelte"
description: "The start page: the list of items."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [SvelteKit app `store-components`](../../../@root.md) › [folder `src`](../../src.md) › [folder `src/routes`](../routes.md) › Svelte component `src/routes/+page.svelte`

# Svelte component `src/routes/+page.svelte`

- Kind: Svelte component
- Code: [`src/routes/+page.svelte`](../../../../../../src/routes/+page.svelte)

## What it does

> The start page: the list of items.

## Entry points and pages

- Page `/` · [`src/routes/+page.svelte`](../../../../../../src/routes/+page.svelte)

## Uses

- [folder `src/lib`](../lib.md) · exact · 1 relation of a part inside · [`src/routes/+page.svelte:4`](../../../../../../src/routes/+page.svelte#L4)
- [folder `src/routes/api`](api.md) · approximate · 1 relation of a part inside · [`src/routes/+page.svelte:6`](../../../../../../src/routes/+page.svelte#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__src__routes___T2bpage_T2esvelte["Svelte component +page.svelte"]:::this
  js_app___Aroot__src__lib["folder lib"]:::outside
  js_app___Aroot__src__routes__api["folder api"]
  js_app___Aroot__src__routes___T2bpage_T2esvelte --> js_app___Aroot__src__lib
  js_app___Aroot__src__routes___T2bpage_T2esvelte -.-> js_app___Aroot__src__routes__api
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
