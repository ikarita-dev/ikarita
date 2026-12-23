---
type: Part
title: "JavaScript file packages/lessons/index.js"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [library `packages/lessons`](../packages-lessons.md) › JavaScript file `packages/lessons/index.js`

# JavaScript file `packages/lessons/index.js`

- Kind: JavaScript file
- Code: [`packages/lessons/index.js`](../../../../packages/lessons/index.js)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [content folder `content`](../../data-store/content-folder-content.md) · approximate · reads `content` · [`packages/lessons/index.js:5`](../../../../packages/lessons/index.js#L5)

## Used by

- [Next.js app `apps/web`](../apps-web.md) · exact · 1 relation of a part inside · [`apps/web/app/learn/page.tsx:2`](../../../../apps/web/app/learn/page.tsx#L2)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  js_app__apps_web("Next.js app apps/web · website"):::outside
  js_app__packages_lessons__index_T2ejs["JavaScript file index.js"]:::this
  js_app__apps_web --> js_app__packages_lessons__index_T2ejs
  js_app__packages_lessons__index_T2ejs -.-> data_store__content_folder_content
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
