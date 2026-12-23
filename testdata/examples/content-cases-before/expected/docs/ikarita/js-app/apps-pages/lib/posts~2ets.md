---
type: Part
title: "TypeScript file apps/pages/lib/posts.ts"
description: "Reads the posts."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `apps/pages`](../../apps-pages.md) › [folder `apps/pages/lib`](../lib.md) › TypeScript file `apps/pages/lib/posts.ts`

# TypeScript file `apps/pages/lib/posts.ts`

- Kind: TypeScript file
- Code: [`apps/pages/lib/posts.ts`](../../../../../apps/pages/lib/posts.ts)

## What it does

> Reads the posts.

## Entry points and pages

None.

## Uses

- [content folder `apps/pages/posts`](../../../data-store/content-folder-apps~2fpages~2fposts.md) · approximate · reads `apps/pages/posts` · [`apps/pages/lib/posts.ts:4`](../../../../../apps/pages/lib/posts.ts#L4)

## Used by

- [folder `apps/pages/app`](../app.md) · exact · 7 relations of parts inside · [`apps/pages/app/a/page.tsx:2`](../../../../../apps/pages/app/a/page.tsx#L2)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fpages_T2fposts[("content folder apps/pages/posts")]:::outside
  js_app__apps_pages__lib__posts_T2ets["TypeScript file posts.ts"]:::this
  js_app__apps_pages__app["folder app"]:::outside
  js_app__apps_pages__lib__posts_T2ets -.-> data_store__content_folder_apps_T2fpages_T2fposts
  js_app__apps_pages__app --> js_app__apps_pages__lib__posts_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
