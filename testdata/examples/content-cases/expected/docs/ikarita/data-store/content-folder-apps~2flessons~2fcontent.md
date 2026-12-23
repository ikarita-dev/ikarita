---
type: Part
title: "content folder apps/lessons/content"
description: "Content folder: files `10 .mdx`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `apps/lessons/content`

# content folder `apps/lessons/content`

- Kind: content folder
- Code: [`apps/lessons/content/`](../../../apps/lessons/content/)

## Used for

`lessons › lib ›`

- [TypeScript file `apps/lessons/lib/content.ts`](../js-app/apps-lessons/lib/content~2ets.md): Reads the lessons. Reads `apps/lessons/content`.

## What it does

- Files: `10 .mdx`
- Folders: `lessons`
- Shown at (approximate): `/learn`

## Uses

None.

## Used by

- [Next.js app `apps/lessons`](../js-app/apps-lessons.md) · approximate · reads `apps/lessons/content`, 1 relation of a part inside · [`apps/lessons/lib/content.ts:4`](../../../apps/lessons/lib/content.ts#L4)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2flessons_T2fcontent[("content folder apps/lessons/content")]:::this
  js_app__apps_lessons("Next.js app apps/lessons · website")
  js_app__apps_lessons -.-> data_store__content_folder_apps_T2flessons_T2fcontent
  classDef this stroke-width:3px
```
