---
type: Part
title: "Astro website site"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Astro website `site`

# Astro website `site`

- Kind: Astro website
- Code: [`package.json`](../../../package.json)
- Tags: `astro`

## What it does

No description in the code.

Not on the map: 1 configuration file.

## Entry points and pages

- Page `/` · [Astro component `src/pages/index.astro`](@root/src/pages/index~2eastro.md) · [`src/pages/index.astro`](../../../src/pages/index.astro)

## Uses

None.

## Used by

- [library `lib`](lib.md) · exact · 1 relation of a part inside · [`lib/a.ts:1`](../../../lib/a.ts#L1)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot("Astro website site"):::this
  js_app__lib("library lib")
  js_app__lib --> js_app___Aroot
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__lib("library lib"):::outside
  subgraph js_app___Aroot ["Astro website site"]
    js_app___Aroot__src["folder src"]
  end
  js_app__lib --> js_app___Aroot__src
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `src`](@root/src.md) · No description in the code. · uses 0, used by 1
