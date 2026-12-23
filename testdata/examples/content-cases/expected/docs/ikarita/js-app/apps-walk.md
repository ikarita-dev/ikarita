---
type: Part
title: "Next.js app apps/walk"
description: "The website walk."
x-ikarita-format: "1"
---

[Map](../README.md) › Next.js app `apps/walk`

# Next.js app `apps/walk`

- Kind: Next.js app
- Output: website
- Code: [`apps/walk/package.json`](../../../apps/walk/package.json)
- Tags: `next`

## What it does

The `description` in `package.json`: The website walk.

## Entry points and pages

- Page `/far` · [TypeScript file `apps/walk/app/far/page.tsx`](apps-walk/app/far/page~2etsx.md) · [`apps/walk/app/far/page.tsx`](../../../apps/walk/app/far/page.tsx)

## Uses

- [content folder `apps/walk/notes`](../data-store/content-folder-apps~2fwalk~2fnotes.md) · approximate · reads `apps/walk/notes`, 1 relation of a part inside · [`apps/walk/lib/a.ts:5`](../../../apps/walk/lib/a.ts#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fwalk_T2fnotes[("content folder apps/walk/notes")]
  js_app__apps_walk("Next.js app apps/walk · website"):::this
  js_app__apps_walk -.-> data_store__content_folder_apps_T2fwalk_T2fnotes
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fwalk_T2fnotes[("content folder apps/walk/notes")]:::outside
  subgraph js_app__apps_walk ["Next.js app apps/walk · website"]
    js_app__apps_walk__app["folder app"]
    js_app__apps_walk__lib["folder lib"]
  end
  js_app__apps_walk__app --> js_app__apps_walk__lib
  js_app__apps_walk__lib -.-> data_store__content_folder_apps_T2fwalk_T2fnotes
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `apps/walk/app`](apps-walk/app.md) · No description yet. · uses 1, used by 0

### Row 2

- [folder `apps/walk/lib`](apps-walk/lib.md) · No description yet. · uses 1, used by 1
