---
type: Part
title: "content folder apps/paths/data"
description: "Content folder: files `2 .json`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `apps/paths/data`

# content folder `apps/paths/data`

- Kind: content folder
- Code: [`apps/paths/data/`](../../../apps/paths/data/)

## Used for

`paths › src ›`

- [TypeScript file `apps/paths/src/prices.ts`](../js-app/apps-paths/src/prices~2ets.md): Reads each price file. Reads `apps/paths/data`.

## What it does

- Files: `2 .json`
- Folders: `eur, usd`

## Uses

None.

## Used by

- [Next.js app `apps/paths`](../js-app/apps-paths.md) · approximate · reads `apps/paths/data`, 1 relation of a part inside · [`apps/paths/src/prices.ts:3`](../../../apps/paths/src/prices.ts#L3)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fpaths_T2fdata[("content folder apps/paths/data")]:::this
  js_app__apps_paths("Next.js app apps/paths · website")
  js_app__apps_paths -.-> data_store__content_folder_apps_T2fpaths_T2fdata
  classDef this stroke-width:3px
```
