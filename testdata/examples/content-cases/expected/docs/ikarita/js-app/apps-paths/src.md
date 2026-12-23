---
type: Part
title: "folder apps/paths/src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `apps/paths`](../apps-paths.md) › folder `apps/paths/src`

# folder `apps/paths/src`

- Kind: folder
- Code: [`apps/paths/src/prices.ts`](../../../../apps/paths/src/prices.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [content folder `apps/paths/data`](../../data-store/content-folder-apps~2fpaths~2fdata.md) · approximate · reads `apps/paths/data`, 1 relation of a part inside · [`apps/paths/src/prices.ts:3`](../../../../apps/paths/src/prices.ts#L3)

## Used by

- [folder `apps/paths/app`](app.md) · exact · 1 relation of a part inside · [`apps/paths/app/page.tsx:2`](../../../../apps/paths/app/page.tsx#L2)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fpaths_T2fdata[("content folder apps/paths/data")]:::outside
  js_app__apps_paths__app["folder app"]
  js_app__apps_paths__src["folder src"]:::this
  js_app__apps_paths__app --> js_app__apps_paths__src
  js_app__apps_paths__src -.-> data_store__content_folder_apps_T2fpaths_T2fdata
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fpaths_T2fdata[("content folder apps/paths/data")]:::outside
  js_app__apps_paths__app["folder app"]:::outside
  subgraph js_app__apps_paths__src ["folder src"]
    js_app__apps_paths__src__prices_T2ets["TypeScript file prices.ts"]
    js_app__apps_paths__src__terms_T2ets["TypeScript file terms.ts"]
  end
  js_app__apps_paths__src__prices_T2ets -.-> data_store__content_folder_apps_T2fpaths_T2fdata
  js_app__apps_paths__app --> js_app__apps_paths__src__terms_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `apps/paths/src/prices.ts`](src/prices~2ets.md) · Reads each price file. · uses 1, used by 0
- [TypeScript file `apps/paths/src/terms.ts`](src/terms~2ets.md) · Reads one file beside code, a file of a test, a file outside and a file by a name. · uses 0, used by 1
