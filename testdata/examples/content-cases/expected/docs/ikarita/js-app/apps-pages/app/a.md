---
type: Part
title: "folder apps/pages/app/a"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `apps/pages`](../../apps-pages.md) › [folder `apps/pages/app`](../app.md) › folder `apps/pages/app/a`

# folder `apps/pages/app/a`

- Kind: folder
- Code: [`apps/pages/app/a/page.tsx`](../../../../../apps/pages/app/a/page.tsx)

## What it does

No description yet.

## Entry points and pages

- Page `/a` · [TypeScript file `apps/pages/app/a/page.tsx`](a/page~2etsx.md) · [`apps/pages/app/a/page.tsx`](../../../../../apps/pages/app/a/page.tsx)

## Uses

- [folder `apps/pages/lib`](../lib.md) · exact · 1 relation of a part inside · [`apps/pages/app/a/page.tsx:2`](../../../../../apps/pages/app/a/page.tsx#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__apps_pages__app__a["folder a"]:::this
  js_app__apps_pages__lib["folder lib"]:::outside
  js_app__apps_pages__app__a --> js_app__apps_pages__lib
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__apps_pages__lib["folder lib"]:::outside
  subgraph js_app__apps_pages__app__a ["folder a"]
    js_app__apps_pages__app__a__page_T2etsx["TypeScript file page.tsx"]
  end
  js_app__apps_pages__app__a__page_T2etsx --> js_app__apps_pages__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `apps/pages/app/a/page.tsx`](a/page~2etsx.md) · The page a. · uses 1, used by 0
