---
type: Part
title: "Next.js app apps/pages"
description: "The website pages."
x-ikarita-format: "1"
---

[Map](../README.md) › Next.js app `apps/pages`

# Next.js app `apps/pages`

- Kind: Next.js app
- Output: website
- Code: [`apps/pages/package.json`](../../../apps/pages/package.json)
- Tags: `next`

## What it does

The `description` in `package.json`: The website pages.

## Entry points and pages

- Page `/a` · [TypeScript file `apps/pages/app/a/page.tsx`](apps-pages/app/a/page~2etsx.md) · [`apps/pages/app/a/page.tsx`](../../../apps/pages/app/a/page.tsx)
- Page `/b` · [TypeScript file `apps/pages/app/b/page.tsx`](apps-pages/app/b/page~2etsx.md) · [`apps/pages/app/b/page.tsx`](../../../apps/pages/app/b/page.tsx)
- Page `/c` · [TypeScript file `apps/pages/app/c/page.tsx`](apps-pages/app/c/page~2etsx.md) · [`apps/pages/app/c/page.tsx`](../../../apps/pages/app/c/page.tsx)
- Page `/d` · [TypeScript file `apps/pages/app/d/page.tsx`](apps-pages/app/d/page~2etsx.md) · [`apps/pages/app/d/page.tsx`](../../../apps/pages/app/d/page.tsx)
- Page `/e` · [TypeScript file `apps/pages/app/e/page.tsx`](apps-pages/app/e/page~2etsx.md) · [`apps/pages/app/e/page.tsx`](../../../apps/pages/app/e/page.tsx)
- Page `/f` · [TypeScript file `apps/pages/app/f/page.tsx`](apps-pages/app/f/page~2etsx.md) · [`apps/pages/app/f/page.tsx`](../../../apps/pages/app/f/page.tsx)
- Page `/g` · [TypeScript file `apps/pages/app/g/page.tsx`](apps-pages/app/g/page~2etsx.md) · [`apps/pages/app/g/page.tsx`](../../../apps/pages/app/g/page.tsx)

## Uses

- [content folder `apps/pages/posts`](../data-store/content-folder-apps~2fpages~2fposts.md) · approximate · reads `apps/pages/posts`, 1 relation of a part inside · [`apps/pages/lib/posts.ts:4`](../../../apps/pages/lib/posts.ts#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fpages_T2fposts[("content folder apps/pages/posts")]
  js_app__apps_pages("Next.js app apps/pages · website"):::this
  js_app__apps_pages -.-> data_store__content_folder_apps_T2fpages_T2fposts
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fpages_T2fposts[("content folder apps/pages/posts")]:::outside
  subgraph js_app__apps_pages ["Next.js app apps/pages · website"]
    js_app__apps_pages__app["folder app"]
    js_app__apps_pages__lib["folder lib"]
  end
  js_app__apps_pages__app --> js_app__apps_pages__lib
  js_app__apps_pages__lib -.-> data_store__content_folder_apps_T2fpages_T2fposts
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `apps/pages/app`](apps-pages/app.md) · No description yet. · uses 1, used by 0

### Row 2

- [folder `apps/pages/lib`](apps-pages/lib.md) · No description yet. · uses 1, used by 1
