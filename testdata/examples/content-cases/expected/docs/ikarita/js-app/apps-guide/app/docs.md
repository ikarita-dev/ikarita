---
type: Part
title: "folder apps/guide/app/docs"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `apps/guide`](../../apps-guide.md) › [folder `apps/guide/app`](../app.md) › folder `apps/guide/app/docs`

# folder `apps/guide/app/docs`

- Kind: folder
- Code: [`apps/guide/app/docs/page.tsx`](../../../../../apps/guide/app/docs/page.tsx)

## What it does

No description yet.

## Entry points and pages

- Page `/docs` · [TypeScript file `apps/guide/app/docs/page.tsx`](docs/page~2etsx.md) · [`apps/guide/app/docs/page.tsx`](../../../../../apps/guide/app/docs/page.tsx)

## Uses

- [content folder `apps/guide/docs`](../../../data-store/content-folder-apps~2fguide~2fdocs.md) · approximate · reads `apps/guide/docs`, 1 relation of a part inside · [`apps/guide/app/docs/page.tsx:4`](../../../../../apps/guide/app/docs/page.tsx#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fguide_T2fdocs[("content folder apps/guide/docs")]:::outside
  js_app__apps_guide__app__docs["folder docs"]:::this
  js_app__apps_guide__app__docs -.-> data_store__content_folder_apps_T2fguide_T2fdocs
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fguide_T2fdocs[("content folder apps/guide/docs")]:::outside
  subgraph js_app__apps_guide__app__docs ["folder docs"]
    js_app__apps_guide__app__docs__page_T2etsx["TypeScript file page.tsx"]
  end
  js_app__apps_guide__app__docs__page_T2etsx -.-> data_store__content_folder_apps_T2fguide_T2fdocs
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `apps/guide/app/docs/page.tsx`](docs/page~2etsx.md) · Shows the guide. · uses 1, used by 0
