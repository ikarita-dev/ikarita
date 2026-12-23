---
type: Part
title: "content folder apps/pages/posts"
description: "Content folder: files `1 .md`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `apps/pages/posts`

# content folder `apps/pages/posts`

- Kind: content folder
- Code: [`apps/pages/posts/`](../../../apps/pages/posts/)

## Used for

`pages › lib ›`

- [TypeScript file `apps/pages/lib/posts.ts`](../js-app/apps-pages/lib/posts~2ets.md): Reads the posts. Reads `apps/pages/posts`.

## What it does

- Files: `1 .md`
- Shown at (approximate): `/a, /b, /c, /d, /e, +2 more`

## Uses

None.

## Used by

- [Next.js app `apps/pages`](../js-app/apps-pages.md) · approximate · reads `apps/pages/posts`, 1 relation of a part inside · [`apps/pages/lib/posts.ts:4`](../../../apps/pages/lib/posts.ts#L4)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fpages_T2fposts[("content folder apps/pages/posts")]:::this
  js_app__apps_pages("Next.js app apps/pages · website")
  js_app__apps_pages -.-> data_store__content_folder_apps_T2fpages_T2fposts
  classDef this stroke-width:3px
```
