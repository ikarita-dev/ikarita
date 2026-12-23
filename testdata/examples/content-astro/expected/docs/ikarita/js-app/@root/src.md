---
type: Part
title: "folder src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Astro website `garden`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/content.config.ts`](../../../../src/content.config.ts)

## What it does

No description yet.

## Entry points and pages

- Page `/blog/[slug]` · [Astro component `src/pages/blog/[slug].astro`](src/pages/blog/~5bslug~5d~2eastro.md) · [`src/pages/blog/[slug].astro`](../../../../src/pages/blog/%5Bslug%5D.astro)
- Page `/notes` · [Astro component `src/pages/notes.astro`](src/pages/notes~2eastro.md) · [`src/pages/notes.astro`](../../../../src/pages/notes.astro)

## Uses

- [content folder `src/data`](../../data-store/content-folder-src~2fdata.md) · approximate · reads `src/data`, 1 relation of a part inside · [`src/content.config.ts:6`](../../../../src/content.config.ts#L6)
- [content folder `src/notes`](../../data-store/content-folder-src~2fnotes.md) · approximate · reads `src/notes`, 1 relation of a part inside · [`src/pages/notes.astro:3`](../../../../src/pages/notes.astro#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_src_T2fdata[("content folder src/data")]:::outside
  data_store__content_folder_src_T2fnotes[("content folder src/notes")]:::outside
  js_app___Aroot__src["folder src"]:::this
  js_app___Aroot__src -.-> data_store__content_folder_src_T2fdata
  js_app___Aroot__src -.-> data_store__content_folder_src_T2fnotes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  data_store__content_folder_src_T2fdata[("content folder src/data")]:::outside
  data_store__content_folder_src_T2fnotes[("content folder src/notes")]:::outside
  subgraph js_app___Aroot__src ["folder src"]
    js_app___Aroot__src__content_T2econfig_T2ets["TypeScript file content.config.ts"]
    js_app___Aroot__src__pages["folder pages"]
  end
  js_app___Aroot__src__content_T2econfig_T2ets -.-> data_store__content_folder_src_T2fdata
  js_app___Aroot__src__pages -.-> data_store__content_folder_src_T2fnotes
  js_app___Aroot__src__pages --> js_app___Aroot__src__content_T2econfig_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `src/pages`](src/pages.md) · No description yet. · uses 2, used by 0

### Row 2

- [TypeScript file `src/content.config.ts`](src/content~2econfig~2ets.md) · The collections of the website. · uses 1, used by 1
