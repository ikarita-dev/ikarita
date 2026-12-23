---
type: Part
title: "folder apps/lessons/lib"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `apps/lessons`](../apps-lessons.md) › folder `apps/lessons/lib`

# folder `apps/lessons/lib`

- Kind: folder
- Code: [`apps/lessons/lib/content.ts`](../../../../apps/lessons/lib/content.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [content folder `apps/lessons/content`](../../data-store/content-folder-apps~2flessons~2fcontent.md) · approximate · reads `apps/lessons/content`, 1 relation of a part inside · [`apps/lessons/lib/content.ts:4`](../../../../apps/lessons/lib/content.ts#L4)

## Used by

- [folder `apps/lessons/app`](app.md) · exact · 1 relation of a part inside · [`apps/lessons/app/learn/page.tsx:2`](../../../../apps/lessons/app/learn/page.tsx#L2)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2flessons_T2fcontent[("content folder apps/lessons/content")]:::outside
  js_app__apps_lessons__app["folder app"]
  js_app__apps_lessons__lib["folder lib"]:::this
  js_app__apps_lessons__app --> js_app__apps_lessons__lib
  js_app__apps_lessons__lib -.-> data_store__content_folder_apps_T2flessons_T2fcontent
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_apps_T2flessons_T2fcontent[("content folder apps/lessons/content")]:::outside
  js_app__apps_lessons__app["folder app"]:::outside
  subgraph js_app__apps_lessons__lib ["folder lib"]
    js_app__apps_lessons__lib__content_T2ets["TypeScript file content.ts"]
  end
  js_app__apps_lessons__lib__content_T2ets -.-> data_store__content_folder_apps_T2flessons_T2fcontent
  js_app__apps_lessons__app --> js_app__apps_lessons__lib__content_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `apps/lessons/lib/content.ts`](lib/content~2ets.md) · Reads the lessons. · uses 1, used by 1
