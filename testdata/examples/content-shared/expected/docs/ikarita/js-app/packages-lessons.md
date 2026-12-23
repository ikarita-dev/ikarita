---
type: Part
title: "library packages/lessons"
description: "Reads the lessons."
x-ikarita-format: "1"
---

[Map](../README.md) › library `packages/lessons`

# library `packages/lessons`

- Kind: library
- Code: [`packages/lessons/package.json`](../../../packages/lessons/package.json)

## What it does

The `description` in `package.json`: Reads the lessons.

## Entry points and pages

None.

## Uses

- [content folder `content`](../data-store/content-folder-content.md) · approximate · reads `content`, 1 relation of a part inside · [`packages/lessons/index.js:5`](../../../packages/lessons/index.js#L5)

## Used by

- [Next.js app `apps/web`](apps-web.md) · exact · package dependency, and 1 relation of a part inside · [`apps/web/package.json:6`](../../../apps/web/package.json#L6)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]
  js_app__apps_web("Next.js app apps/web · website")
  js_app__packages_lessons("library packages/lessons"):::this
  js_app__apps_web --> js_app__packages_lessons
  js_app__packages_lessons -.-> data_store__content_folder_content
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  js_app__apps_web("Next.js app apps/web · website"):::outside
  subgraph js_app__packages_lessons ["library packages/lessons"]
    js_app__packages_lessons__index_T2ejs["JavaScript file index.js"]
  end
  js_app__apps_web --> js_app__packages_lessons__index_T2ejs
  js_app__packages_lessons__index_T2ejs -.-> data_store__content_folder_content
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `packages/lessons/index.js`](packages-lessons/index~2ejs.md) · No description yet. · uses 1, used by 1
