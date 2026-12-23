---
type: Part
title: "folder apps/pages/lib"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `apps/pages`](../apps-pages.md) › folder `apps/pages/lib`

# folder `apps/pages/lib`

- Kind: folder
- Code: [`apps/pages/lib/posts.ts`](../../../../apps/pages/lib/posts.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [content folder `apps/pages/posts`](../../data-store/content-folder-apps~2fpages~2fposts.md) · approximate · reads `apps/pages/posts`, 1 relation of a part inside · [`apps/pages/lib/posts.ts:4`](../../../../apps/pages/lib/posts.ts#L4)

## Used by

- [folder `apps/pages/app`](app.md) · exact · 7 relations of parts inside · [`apps/pages/app/a/page.tsx:2`](../../../../apps/pages/app/a/page.tsx#L2)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fpages_T2fposts[("content folder apps/pages/posts")]:::outside
  js_app__apps_pages__app["folder app"]
  js_app__apps_pages__lib["folder lib"]:::this
  js_app__apps_pages__app --> js_app__apps_pages__lib
  js_app__apps_pages__lib -.-> data_store__content_folder_apps_T2fpages_T2fposts
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fpages_T2fposts[("content folder apps/pages/posts")]:::outside
  js_app__apps_pages__app["folder app"]:::outside
  subgraph js_app__apps_pages__lib ["folder lib"]
    js_app__apps_pages__lib__posts_T2ets["TypeScript file posts.ts"]
  end
  js_app__apps_pages__lib__posts_T2ets -.-> data_store__content_folder_apps_T2fpages_T2fposts
  js_app__apps_pages__app --> js_app__apps_pages__lib__posts_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `apps/pages/lib/posts.ts`](lib/posts~2ets.md) · Reads the posts. · uses 1, used by 1
