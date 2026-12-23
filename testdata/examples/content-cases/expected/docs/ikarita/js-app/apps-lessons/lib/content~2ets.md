---
type: Part
title: "TypeScript file apps/lessons/lib/content.ts"
description: "Reads the lessons."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `apps/lessons`](../../apps-lessons.md) › [folder `apps/lessons/lib`](../lib.md) › TypeScript file `apps/lessons/lib/content.ts`

# TypeScript file `apps/lessons/lib/content.ts`

- Kind: TypeScript file
- Code: [`apps/lessons/lib/content.ts`](../../../../../apps/lessons/lib/content.ts)

## What it does

> Reads the lessons.

## Entry points and pages

None.

## Uses

- [content folder `apps/lessons/content`](../../../data-store/content-folder-apps~2flessons~2fcontent.md) · approximate · reads `apps/lessons/content` · [`apps/lessons/lib/content.ts:4`](../../../../../apps/lessons/lib/content.ts#L4)

## Used by

- [folder `apps/lessons/app`](../app.md) · exact · 1 relation of a part inside · [`apps/lessons/app/learn/page.tsx:2`](../../../../../apps/lessons/app/learn/page.tsx#L2)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2flessons_T2fcontent[("content folder apps/lessons/content")]:::outside
  js_app__apps_lessons__lib__content_T2ets["TypeScript file content.ts"]:::this
  js_app__apps_lessons__app["folder app"]:::outside
  js_app__apps_lessons__lib__content_T2ets -.-> data_store__content_folder_apps_T2flessons_T2fcontent
  js_app__apps_lessons__app --> js_app__apps_lessons__lib__content_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
