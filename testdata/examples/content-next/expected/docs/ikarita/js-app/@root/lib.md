---
type: Part
title: "folder lib"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `school-web`](../@root.md) › folder `lib`

# folder `lib`

- Kind: folder
- Code: [`lib/content.ts`](../../../../lib/content.ts)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [content folder `content`](../../data-store/content-folder-content.md) · approximate · reads `content`, 1 relation of a part inside · [`lib/content.ts:8`](../../../../lib/content.ts#L8)

## Used by

- [folder `app`](app.md) · exact · 3 relations of parts inside · [`app/api/search/route.ts:2`](../../../../app/api/search/route.ts#L2)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  js_app___Aroot__app["folder app"]
  js_app___Aroot__lib["folder lib"]:::this
  js_app___Aroot__app --> js_app___Aroot__lib
  js_app___Aroot__lib -.-> data_store__content_folder_content
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  js_app___Aroot__app["folder app"]:::outside
  subgraph js_app___Aroot__lib ["folder lib"]
    js_app___Aroot__lib__content_T2ets["TypeScript file content.ts"]
  end
  js_app___Aroot__lib__content_T2ets -.-> data_store__content_folder_content
  js_app___Aroot__app --> js_app___Aroot__lib__content_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `lib/content.ts`](lib/content~2ets.md) · Reads the lessons and the glossary from the content folder. · uses 1, used by 1
