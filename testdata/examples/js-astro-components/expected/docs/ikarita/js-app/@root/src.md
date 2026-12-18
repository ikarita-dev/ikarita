---
type: Part
title: "folder src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Astro website `blog-components`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/layouts/Base.astro`](../../../../src/layouts/Base.astro)

## What it does

No description in the code.

## Entry points and pages

- REST `GET /api/search` · [TypeScript file `src/pages/api/search.ts`](src/pages/api/search~2ets.md) · [`src/pages/api/search.ts:1`](../../../../src/pages/api/search.ts#L1)
- REST `GET /feed.xml` · [TypeScript file `src/pages/feed.xml.ts`](src/pages/feed~2exml~2ets.md) · [`src/pages/feed.xml.ts:1`](../../../../src/pages/feed.xml.ts#L1)
- Page `/` · [Astro component `src/pages/index.astro`](src/pages/index~2eastro.md) · [`src/pages/index.astro`](../../../../src/pages/index.astro)
- Page `/about` · [folder `src/pages`](src/pages.md) · [`src/pages/about.html`](../../../../src/pages/about.html)
- Page `/blog/[slug]` · [folder `src/pages`](src/pages.md) · [`src/pages/blog/[slug].md`](../../../../src/pages/blog/%5Bslug%5D.md)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 3 parts inside, 0 related parts outside and 2 relations.

```mermaid
flowchart TB
  subgraph js_app___Aroot__src ["folder src"]
    js_app___Aroot__src__layouts["folder layouts"]
    js_app___Aroot__src__pages["folder pages"]
    js_app___Aroot__src__scripts["folder scripts"]
  end
  js_app___Aroot__src__pages --> js_app___Aroot__src__layouts
  js_app___Aroot__src__pages --> js_app___Aroot__src__scripts
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `src/pages`](src/pages.md) · No description in the code. · uses 2, used by 0

### Row 2

- [folder `src/layouts`](src/layouts.md) · No description in the code. · uses 0, used by 1
- [folder `src/scripts`](src/scripts.md) · No description in the code. · uses 0, used by 1
