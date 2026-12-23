---
type: Part
title: "Next.js app apps/lessons"
description: "The website lessons."
x-ikarita-format: "1"
---

[Map](../README.md) › Next.js app `apps/lessons`

# Next.js app `apps/lessons`

- Kind: Next.js app
- Output: website
- Code: [`apps/lessons/package.json`](../../../apps/lessons/package.json)
- Tags: `next`

## What it does

The `description` in `package.json`: The website lessons.

## Entry points and pages

- Page `/learn` · [TypeScript file `apps/lessons/app/learn/page.tsx`](apps-lessons/app/learn/page~2etsx.md) · [`apps/lessons/app/learn/page.tsx`](../../../apps/lessons/app/learn/page.tsx)

## Uses

- [content folder `apps/lessons/content`](../data-store/content-folder-apps~2flessons~2fcontent.md) · approximate · reads `apps/lessons/content`, 1 relation of a part inside · [`apps/lessons/lib/content.ts:4`](../../../apps/lessons/lib/content.ts#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2flessons_T2fcontent[("content folder apps/lessons/content")]
  js_app__apps_lessons("Next.js app apps/lessons · website"):::this
  js_app__apps_lessons -.-> data_store__content_folder_apps_T2flessons_T2fcontent
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_apps_T2flessons_T2fcontent[("content folder apps/lessons/content")]:::outside
  subgraph js_app__apps_lessons ["Next.js app apps/lessons · website"]
    js_app__apps_lessons__app["folder app"]
    js_app__apps_lessons__lib["folder lib"]
  end
  js_app__apps_lessons__app --> js_app__apps_lessons__lib
  js_app__apps_lessons__lib -.-> data_store__content_folder_apps_T2flessons_T2fcontent
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `apps/lessons/app`](apps-lessons/app.md) · No description yet. · uses 1, used by 0

### Row 2

- [folder `apps/lessons/lib`](apps-lessons/lib.md) · No description yet. · uses 1, used by 1
