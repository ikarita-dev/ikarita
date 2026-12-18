---
type: Part
title: "folder src/pages"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Astro website `blog-components`](../../@root.md) › [folder `src`](../src.md) › folder `src/pages`

# folder `src/pages`

- Kind: folder
- Code: [`src/pages/_draft.astro`](../../../../../src/pages/_draft.astro)

## What it does

No description in the code.

## Entry points and pages

- REST `GET /api/search` · [TypeScript file `src/pages/api/search.ts`](pages/api/search~2ets.md) · [`src/pages/api/search.ts:1`](../../../../../src/pages/api/search.ts#L1)
- REST `GET /feed.xml` · [TypeScript file `src/pages/feed.xml.ts`](pages/feed~2exml~2ets.md) · [`src/pages/feed.xml.ts:1`](../../../../../src/pages/feed.xml.ts#L1)
- Page `/` · [Astro component `src/pages/index.astro`](pages/index~2eastro.md) · [`src/pages/index.astro`](../../../../../src/pages/index.astro)
- Page `/about` · [`src/pages/about.html`](../../../../../src/pages/about.html)
- Page `/blog/[slug]` · [`src/pages/blog/[slug].md`](../../../../../src/pages/blog/%5Bslug%5D.md)

## Uses

- [folder `src/layouts`](layouts.md) · exact · 1 relation of a part inside · [`src/pages/index.astro:3`](../../../../../src/pages/index.astro#L3)
- [folder `src/scripts`](scripts.md) · exact · 1 relation of a part inside · [`src/pages/index.astro:7`](../../../../../src/pages/index.astro#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__src__layouts["folder layouts"]
  js_app___Aroot__src__pages["folder pages"]:::this
  js_app___Aroot__src__scripts["folder scripts"]
  js_app___Aroot__src__pages --> js_app___Aroot__src__layouts
  js_app___Aroot__src__pages --> js_app___Aroot__src__scripts
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  js_app___Aroot__src__layouts["folder layouts"]:::outside
  js_app___Aroot__src__scripts["folder scripts"]:::outside
  subgraph js_app___Aroot__src__pages ["folder pages"]
    js_app___Aroot__src__pages___Udraft_T2eastro["Astro component _draft.astro"]
    js_app___Aroot__src__pages__feed_T2exml_T2ets["TypeScript file feed.xml.ts"]
    js_app___Aroot__src__pages__index_T2eastro["Astro component index.astro"]
    js_app___Aroot__src__pages__api["folder api"]
  end
  js_app___Aroot__src__pages__index_T2eastro --> js_app___Aroot__src__layouts
  js_app___Aroot__src__pages__index_T2eastro --> js_app___Aroot__src__scripts
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Astro component `src/pages/_draft.astro`](pages/_draft~2eastro.md) · No description in the code. · uses 0, used by 0
- [TypeScript file `src/pages/feed.xml.ts`](pages/feed~2exml~2ets.md) · No description in the code. · uses 0, used by 0
- [Astro component `src/pages/index.astro`](pages/index~2eastro.md) · The home page: the hero and the latest posts. · uses 2, used by 0
- [folder `src/pages/api`](pages/api.md) · No description in the code. · uses 0, used by 0
