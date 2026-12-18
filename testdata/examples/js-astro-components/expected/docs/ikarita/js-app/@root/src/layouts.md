---
type: Part
title: "folder src/layouts"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Astro website `blog-components`](../../@root.md) › [folder `src`](../src.md) › folder `src/layouts`

# folder `src/layouts`

- Kind: folder
- Code: [`src/layouts/Base.astro`](../../../../../src/layouts/Base.astro)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `src/pages`](pages.md) · exact · 1 relation of a part inside · [`src/pages/index.astro:3`](../../../../../src/pages/index.astro#L3)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__src__layouts["folder layouts"]:::this
  js_app___Aroot__src__pages["folder pages"]
  js_app___Aroot__src__pages --> js_app___Aroot__src__layouts
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot__src__pages["folder pages"]:::outside
  subgraph js_app___Aroot__src__layouts ["folder layouts"]
    js_app___Aroot__src__layouts___Pb_Pase_T2eastro["Astro component Base.astro"]
  end
  js_app___Aroot__src__pages --> js_app___Aroot__src__layouts___Pb_Pase_T2eastro
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Astro component `src/layouts/Base.astro`](layouts/+b+ase~2eastro.md) · The layout of each page. · uses 0, used by 1
