---
type: Part
title: "folder src/lib"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [SvelteKit app `store-components`](../../@root.md) › [folder `src`](../src.md) › folder `src/lib`

# folder `src/lib`

- Kind: folder
- Code: [`src/lib/Counter.svelte`](../../../../../src/lib/Counter.svelte)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `src/routes`](routes.md) · exact · 1 relation of a part inside · [`src/routes/+page.svelte:4`](../../../../../src/routes/+page.svelte#L4)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__src__lib["folder lib"]:::this
  js_app___Aroot__src__routes["folder routes"]
  js_app___Aroot__src__routes --> js_app___Aroot__src__lib
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot__src__routes["folder routes"]:::outside
  subgraph js_app___Aroot__src__lib ["folder lib"]
    js_app___Aroot__src__lib___Pc_Pounter_T2esvelte["Svelte component Counter.svelte"]
  end
  js_app___Aroot__src__routes --> js_app___Aroot__src__lib___Pc_Pounter_T2esvelte
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Svelte component `src/lib/Counter.svelte`](lib/+c+ounter~2esvelte.md) · A button that counts the clicks of the person. · uses 0, used by 1
