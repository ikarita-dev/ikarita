---
type: Part
title: "Next.js app school-web"
description: "The website of the school."
x-ikarita-format: "1"
---

[Map](../README.md) › Next.js app `school-web`

# Next.js app `school-web`

- Kind: Next.js app
- Output: website
- Code: [`package.json`](../../../package.json)
- Tags: `next`

## What it does

The `description` in `package.json`: The website of the school.

## Entry points and pages

- REST `GET /api/search` · [TypeScript file `app/api/search/route.ts`](@root/app/api/search/route~2ets.md) · [`app/api/search/route.ts:4`](../../../app/api/search/route.ts#L4)
- Page `/` · [TypeScript file `app/page.tsx`](@root/app/page~2etsx.md) · [`app/page.tsx`](../../../app/page.tsx)
- Page `/help/a.html` · [static folder `public`](@root/public.md) · [`public/help/a.html`](../../../public/help/a.html)
- Page `/learn` · [TypeScript file `app/learn/page.tsx`](@root/app/learn/page~2etsx.md) · [`app/learn/page.tsx`](../../../app/learn/page.tsx)
- Page `/learn/[slug]` · [TypeScript file `app/learn/[slug]/page.tsx`](@root/app/learn/~5bslug~5d/page~2etsx.md) · [`app/learn/[slug]/page.tsx`](../../../app/learn/%5Bslug%5D/page.tsx)

## Uses

- [content folder `content`](../data-store/content-folder-content.md) · approximate · reads `content`, 1 relation of a part inside · [`lib/content.ts:8`](../../../lib/content.ts#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]
  js_app___Aroot("Next.js app school-web · website"):::this
  js_app___Aroot -.-> data_store__content_folder_content
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  subgraph js_app___Aroot ["Next.js app school-web · website"]
    js_app___Aroot__app["folder app"]
    js_app___Aroot__lib["folder lib"]
    js_app___Aroot__public["static folder public"]
  end
  js_app___Aroot__app --> js_app___Aroot__lib
  js_app___Aroot__lib -.-> data_store__content_folder_content
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app`](@root/app.md) · No description in the code. · uses 1, used by 0
- [static folder `public`](@root/public.md) · Static folder: files `2 .svg, 1 .html, 1 .txt, 1 other`. · uses 0, used by 0

### Row 2

- [folder `lib`](@root/lib.md) · No description in the code. · uses 1, used by 1
