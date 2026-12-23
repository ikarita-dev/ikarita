---
type: Part
title: "Next.js app apps/paths"
description: "The website paths."
x-ikarita-format: "1"
---

[Map](../README.md) › Next.js app `apps/paths`

# Next.js app `apps/paths`

- Kind: Next.js app
- Output: website
- Code: [`apps/paths/package.json`](../../../apps/paths/package.json)
- Tags: `next`

## What it does

The `description` in `package.json`: The website paths.

## Entry points and pages

- Page `/` · [TypeScript file `apps/paths/app/page.tsx`](apps-paths/app/page~2etsx.md) · [`apps/paths/app/page.tsx`](../../../apps/paths/app/page.tsx)

## Uses

- [content folder `apps/paths/data`](../data-store/content-folder-apps~2fpaths~2fdata.md) · approximate · reads `apps/paths/data`, 1 relation of a part inside · [`apps/paths/src/prices.ts:3`](../../../apps/paths/src/prices.ts#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fpaths_T2fdata[("content folder apps/paths/data")]
  js_app__apps_paths("Next.js app apps/paths · website"):::this
  js_app__apps_paths -.-> data_store__content_folder_apps_T2fpaths_T2fdata
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fpaths_T2fdata[("content folder apps/paths/data")]:::outside
  subgraph js_app__apps_paths ["Next.js app apps/paths · website"]
    js_app__apps_paths__app["folder app"]
    js_app__apps_paths__src["folder src"]
  end
  js_app__apps_paths__app --> js_app__apps_paths__src
  js_app__apps_paths__src -.-> data_store__content_folder_apps_T2fpaths_T2fdata
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `apps/paths/app`](apps-paths/app.md) · No description yet. · uses 1, used by 0

### Row 2

- [folder `apps/paths/src`](apps-paths/src.md) · No description yet. · uses 1, used by 1
