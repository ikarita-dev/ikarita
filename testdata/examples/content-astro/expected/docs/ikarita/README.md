---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- components that a template uses with no import line
- entry points of frameworks with no pattern
- files that JavaScript loads with new URL or import.meta.glob
  - [`src/pages/notes.astro:3`](../../src/pages/notes.astro#L3)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

4 of 7 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Astro component `src/pages/notes.astro`](js-app/@root/src/pages/notes~2eastro.md) · [`src/pages/notes.astro`](../../src/pages/notes.astro)
- [folder `src`](js-app/@root/src.md) · [`src/content.config.ts`](../../src/content.config.ts)
- [folder `src/pages`](js-app/@root/src/pages.md) · [`src/pages/blog/[slug].astro`](../../src/pages/blog/%5Bslug%5D.astro)
- [folder `src/pages/blog`](js-app/@root/src/pages/blog.md) · [`src/pages/blog/[slug].astro`](../../src/pages/blog/%5Bslug%5D.astro)

## The top of the repository

The top of the repository has 3 parts and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_src_T2fdata[("content folder src/data")]
  data_store__content_folder_src_T2fnotes[("content folder src/notes")]
  js_app___Aroot("Astro website garden")
  js_app___Aroot -.-> data_store__content_folder_src_T2fdata
  js_app___Aroot -.-> data_store__content_folder_src_T2fnotes
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Astro website `garden`](js-app/@root.md) · A website about a garden. · uses 2, used by 0

### Row 2

- [content folder `src/data`](data-store/content-folder-src~2fdata.md) · Content folder: files `2 .md`. · uses 0, used by 1
- [content folder `src/notes`](data-store/content-folder-src~2fnotes.md) · Content folder: files `1 .md`. · uses 0, used by 1
