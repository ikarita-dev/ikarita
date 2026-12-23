---
type: Part
title: "TypeScript file src/content.config.ts"
description: "The collections of the website."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Astro website `garden`](../../@root.md) › [folder `src`](../src.md) › TypeScript file `src/content.config.ts`

# TypeScript file `src/content.config.ts`

- Kind: TypeScript file
- Code: [`src/content.config.ts`](../../../../../src/content.config.ts)

## What it does

> The collections of the website.

## Entry points and pages

None.

## Uses

- [content folder `src/data`](../../../data-store/content-folder-src~2fdata.md) · approximate · reads `src/data` · [`src/content.config.ts:6`](../../../../../src/content.config.ts#L6)

## Used by

- [folder `src/pages`](pages.md) · exact · 1 relation of a part inside · [`src/pages/blog/[slug].astro:3`](../../../../../src/pages/blog/%5Bslug%5D.astro#L3)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_src_T2fdata[("content folder src/data")]:::outside
  js_app___Aroot__src__content_T2econfig_T2ets["TypeScript file content.config.ts"]:::this
  js_app___Aroot__src__pages["folder pages"]
  js_app___Aroot__src__content_T2econfig_T2ets -.-> data_store__content_folder_src_T2fdata
  js_app___Aroot__src__pages --> js_app___Aroot__src__content_T2econfig_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
