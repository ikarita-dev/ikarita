---
type: Part
title: "TypeScript file lib/content.ts"
description: "Reads the lessons and the glossary from the content folder."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `school-web`](../../@root.md) › [folder `lib`](../lib.md) › TypeScript file `lib/content.ts`

# TypeScript file `lib/content.ts`

- Kind: TypeScript file
- Code: [`lib/content.ts`](../../../../../lib/content.ts)

## What it does

> Reads the lessons and the glossary from the content folder.

## Entry points and pages

None.

## Uses

- [content folder `content`](../../../data-store/content-folder-content.md) · approximate · reads `content` · [`lib/content.ts:8`](../../../../../lib/content.ts#L8)

## Used by

- [folder `app`](../app.md) · exact · 3 relations of parts inside · [`app/api/search/route.ts:2`](../../../../../app/api/search/route.ts#L2)

## Addresses to check

- `/api/search`

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  js_app___Aroot__lib__content_T2ets["TypeScript file content.ts"]:::this
  js_app___Aroot__app["folder app"]:::outside
  js_app___Aroot__lib__content_T2ets -.-> data_store__content_folder_content
  js_app___Aroot__app --> js_app___Aroot__lib__content_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
