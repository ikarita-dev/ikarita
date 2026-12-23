---
type: Part
title: "folder src/pages/blog"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Astro website `garden`](../../../@root.md) › [folder `src`](../../src.md) › [folder `src/pages`](../pages.md) › folder `src/pages/blog`

# folder `src/pages/blog`

- Kind: folder
- Code: [`src/pages/blog/[slug].astro`](../../../../../../src/pages/blog/%5Bslug%5D.astro)

## What it does

No description yet.

## Entry points and pages

- Page `/blog/[slug]` · [Astro component `src/pages/blog/[slug].astro`](blog/~5bslug~5d~2eastro.md) · [`src/pages/blog/[slug].astro`](../../../../../../src/pages/blog/%5Bslug%5D.astro)

## Uses

- [TypeScript file `src/content.config.ts`](../content~2econfig~2ets.md) · exact · 1 relation of a part inside · [`src/pages/blog/[slug].astro:3`](../../../../../../src/pages/blog/%5Bslug%5D.astro#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__src__content_T2econfig_T2ets["TypeScript file content.config.ts"]:::outside
  js_app___Aroot__src__pages__blog["folder blog"]:::this
  js_app___Aroot__src__pages__blog --> js_app___Aroot__src__content_T2econfig_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot__src__content_T2econfig_T2ets["TypeScript file content.config.ts"]:::outside
  subgraph js_app___Aroot__src__pages__blog ["folder blog"]
    js_app___Aroot__src__pages__blog___T5bslug_T5d_T2eastro["Astro component [slug].astro"]
  end
  js_app___Aroot__src__pages__blog___T5bslug_T5d_T2eastro --> js_app___Aroot__src__content_T2econfig_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Astro component `src/pages/blog/[slug].astro`](blog/~5bslug~5d~2eastro.md) · One article of the blog. · uses 1, used by 0
