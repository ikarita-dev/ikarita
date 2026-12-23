---
type: Part
title: "folder src/pages"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Astro website `garden`](../../@root.md) › [folder `src`](../src.md) › folder `src/pages`

# folder `src/pages`

- Kind: folder
- Code: [`src/pages/blog/[slug].astro`](../../../../../src/pages/blog/%5Bslug%5D.astro)

## What it does

No description yet.

## Entry points and pages

- Page `/blog/[slug]` · [Astro component `src/pages/blog/[slug].astro`](pages/blog/~5bslug~5d~2eastro.md) · [`src/pages/blog/[slug].astro`](../../../../../src/pages/blog/%5Bslug%5D.astro)
- Page `/notes` · [Astro component `src/pages/notes.astro`](pages/notes~2eastro.md) · [`src/pages/notes.astro`](../../../../../src/pages/notes.astro)

## Uses

- [content folder `src/notes`](../../../data-store/content-folder-src~2fnotes.md) · approximate · reads `src/notes`, 1 relation of a part inside · [`src/pages/notes.astro:3`](../../../../../src/pages/notes.astro#L3)
- [TypeScript file `src/content.config.ts`](content~2econfig~2ets.md) · exact · 1 relation of a part inside · [`src/pages/blog/[slug].astro:3`](../../../../../src/pages/blog/%5Bslug%5D.astro#L3)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_src_T2fnotes[("content folder src/notes")]:::outside
  js_app___Aroot__src__content_T2econfig_T2ets["TypeScript file content.config.ts"]
  js_app___Aroot__src__pages["folder pages"]:::this
  js_app___Aroot__src__pages -.-> data_store__content_folder_src_T2fnotes
  js_app___Aroot__src__pages --> js_app___Aroot__src__content_T2econfig_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_src_T2fnotes[("content folder src/notes")]:::outside
  js_app___Aroot__src__content_T2econfig_T2ets["TypeScript file content.config.ts"]:::outside
  subgraph js_app___Aroot__src__pages ["folder pages"]
    js_app___Aroot__src__pages__notes_T2eastro["Astro component notes.astro"]
    js_app___Aroot__src__pages__blog["folder blog"]
  end
  js_app___Aroot__src__pages__notes_T2eastro -.-> data_store__content_folder_src_T2fnotes
  js_app___Aroot__src__pages__blog --> js_app___Aroot__src__content_T2econfig_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Astro component `src/pages/notes.astro`](pages/notes~2eastro.md) · No description yet. · uses 1, used by 0
- [folder `src/pages/blog`](pages/blog.md) · No description yet. · uses 1, used by 0
