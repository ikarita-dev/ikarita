---
type: Part
title: "content folder apps/walk/notes"
description: "Content folder: files `1 .md`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `apps/walk/notes`

# content folder `apps/walk/notes`

- Kind: content folder
- Code: [`apps/walk/notes/`](../../../apps/walk/notes/)

## Used for

`walk › lib ›`

- [TypeScript file `apps/walk/lib/a.ts`](../js-app/apps-walk/lib/a~2ets.md): Reads the notes; it and b.ts import each other. Reads `apps/walk/notes`.

## What it does

- Files: `1 .md`

## Uses

None.

## Used by

- [Next.js app `apps/walk`](../js-app/apps-walk.md) · approximate · reads `apps/walk/notes`, 1 relation of a part inside · [`apps/walk/lib/a.ts:5`](../../../apps/walk/lib/a.ts#L5)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fwalk_T2fnotes[("content folder apps/walk/notes")]:::this
  js_app__apps_walk("Next.js app apps/walk · website")
  js_app__apps_walk -.-> data_store__content_folder_apps_T2fwalk_T2fnotes
  classDef this stroke-width:3px
```
