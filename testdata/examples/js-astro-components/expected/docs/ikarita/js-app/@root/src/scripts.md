---
type: Part
title: "folder src/scripts"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Astro website `blog-components`](../../@root.md) › [folder `src`](../src.md) › folder `src/scripts`

# folder `src/scripts`

- Kind: folder
- Code: [`src/scripts/menu.ts`](../../../../../src/scripts/menu.ts)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `src/pages`](pages.md) · exact · 1 relation of a part inside · [`src/pages/index.astro:7`](../../../../../src/pages/index.astro#L7)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__src__pages["folder pages"]
  js_app___Aroot__src__scripts["folder scripts"]:::this
  js_app___Aroot__src__pages --> js_app___Aroot__src__scripts
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot__src__pages["folder pages"]:::outside
  subgraph js_app___Aroot__src__scripts ["folder scripts"]
    js_app___Aroot__src__scripts__menu_T2ets["TypeScript file menu.ts"]
  end
  js_app___Aroot__src__pages --> js_app___Aroot__src__scripts__menu_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `src/scripts/menu.ts`](scripts/menu~2ets.md) · The menu of the small screens: it opens and closes the list of links. · uses 0, used by 1
