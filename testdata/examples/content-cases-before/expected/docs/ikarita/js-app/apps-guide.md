---
type: Part
title: "Next.js app apps/guide"
description: "The website guide."
x-ikarita-format: "1"
---

[Map](../README.md) › Next.js app `apps/guide`

# Next.js app `apps/guide`

- Kind: Next.js app
- Output: website
- Code: [`apps/guide/package.json`](../../../apps/guide/package.json)
- Tags: `next`

## What it does

The `description` in `package.json`: The website guide.

## Entry points and pages

- Page `/docs` · [TypeScript file `apps/guide/app/docs/page.tsx`](apps-guide/app/docs/page~2etsx.md) · [`apps/guide/app/docs/page.tsx`](../../../apps/guide/app/docs/page.tsx)

## Uses

- [content folder `apps/guide/docs`](../data-store/content-folder-apps~2fguide~2fdocs.md) · approximate · reads `apps/guide/docs`, 1 relation of a part inside · [`apps/guide/app/docs/page.tsx:4`](../../../apps/guide/app/docs/page.tsx#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fguide_T2fdocs[("content folder apps/guide/docs")]
  js_app__apps_guide("Next.js app apps/guide · website"):::this
  js_app__apps_guide -.-> data_store__content_folder_apps_T2fguide_T2fdocs
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fguide_T2fdocs[("content folder apps/guide/docs")]:::outside
  subgraph js_app__apps_guide ["Next.js app apps/guide · website"]
    js_app__apps_guide__app["folder app"]
  end
  js_app__apps_guide__app -.-> data_store__content_folder_apps_T2fguide_T2fdocs
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `apps/guide/app`](apps-guide/app.md) · No description yet. · uses 1, used by 0
