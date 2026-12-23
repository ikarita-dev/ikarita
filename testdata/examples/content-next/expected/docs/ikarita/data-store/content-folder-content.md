---
type: Part
title: "content folder content"
description: "Content folder: files `3 .mdx, 1 .md`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `content`

# content folder `content`

- Kind: content folder
- Code: [`content/`](../../../content/)

## Used for

`school-web › lib ›`

- [TypeScript file `lib/content.ts`](../js-app/@root/lib/content~2ets.md): Reads the lessons and the glossary from the content folder. Reads `content`.

## What it does

- Files: `3 .mdx, 1 .md`
- Folders: `lessons`
- Shown at (approximate): `/learn, /learn/[slug], GET /api/search`

## Uses

None.

## Used by

- [Next.js app `school-web`](../js-app/@root.md) · approximate · reads `content`, 1 relation of a part inside · [`lib/content.ts:8`](../../../lib/content.ts#L8)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::this
  js_app___Aroot("Next.js app school-web · website")
  js_app___Aroot -.-> data_store__content_folder_content
  classDef this stroke-width:3px
```
