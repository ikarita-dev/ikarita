---
type: Part
title: "folder src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Astro website `site`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/Menu.vue`](../../../../src/Menu.vue)

## What it does

No description in the code.

## Entry points and pages

- Page `/` · [Astro component `src/pages/index.astro`](src/pages/index~2eastro.md) · [`src/pages/index.astro`](../../../../src/pages/index.astro)

## Uses

None.

## Used by

- [library `lib`](../lib.md) · exact · 1 relation of a part inside · [`lib/a.ts:1`](../../../../lib/a.ts#L1)

## Neighbours

```mermaid
flowchart TB
  js_app__lib("library lib"):::outside
  js_app___Aroot__src["folder src"]:::this
  js_app__lib --> js_app___Aroot__src
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__lib("library lib"):::outside
  subgraph js_app___Aroot__src ["folder src"]
    js_app___Aroot__src___Pm_Penu_T2evue["Vue component Menu.vue"]
    js_app___Aroot__src__pages["folder pages"]
  end
  js_app__lib --> js_app___Aroot__src___Pm_Penu_T2evue
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Vue component `src/Menu.vue`](src/+m+enu~2evue.md) · No description in the code. · uses 0, used by 1
- [folder `src/pages`](src/pages.md) · No description in the code. · uses 0, used by 0
