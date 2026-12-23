---
type: Part
title: "Astro website garden"
description: "A website about a garden."
x-ikarita-format: "1"
---

[Map](../README.md) › Astro website `garden`

# Astro website `garden`

- Kind: Astro website
- Code: [`package.json`](../../../package.json)
- Tags: `astro`

## What it does

The `description` in `package.json`: A website about a garden.

## Entry points and pages

- Page `/blog/[slug]` · [Astro component `src/pages/blog/[slug].astro`](@root/src/pages/blog/~5bslug~5d~2eastro.md) · [`src/pages/blog/[slug].astro`](../../../src/pages/blog/%5Bslug%5D.astro)
- Page `/notes` · [Astro component `src/pages/notes.astro`](@root/src/pages/notes~2eastro.md) · [`src/pages/notes.astro`](../../../src/pages/notes.astro)

## Uses

- [content folder `src/data`](../data-store/content-folder-src~2fdata.md) · approximate · reads `src/data`, 1 relation of a part inside · [`src/content.config.ts:6`](../../../src/content.config.ts#L6)
- [content folder `src/notes`](../data-store/content-folder-src~2fnotes.md) · approximate · reads `src/notes`, 1 relation of a part inside · [`src/pages/notes.astro:3`](../../../src/pages/notes.astro#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_src_T2fdata[("content folder src/data")]
  data_store__content_folder_src_T2fnotes[("content folder src/notes")]
  js_app___Aroot("Astro website garden"):::this
  js_app___Aroot -.-> data_store__content_folder_src_T2fdata
  js_app___Aroot -.-> data_store__content_folder_src_T2fnotes
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_src_T2fdata[("content folder src/data")]:::outside
  data_store__content_folder_src_T2fnotes[("content folder src/notes")]:::outside
  subgraph js_app___Aroot ["Astro website garden"]
    js_app___Aroot__src["folder src"]
    js_app___Aroot__public["static folder public"]
  end
  js_app___Aroot__src -.-> data_store__content_folder_src_T2fdata
  js_app___Aroot__src -.-> data_store__content_folder_src_T2fnotes
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `src`](@root/src.md) · No description yet. · uses 2, used by 0
- [static folder `public`](@root/public.md) · Static folder: files `1 .svg`. · uses 0, used by 0
