---
type: Part
title: "folder apps/paths/app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `apps/paths`](../apps-paths.md) › folder `apps/paths/app`

# folder `apps/paths/app`

- Kind: folder
- Code: [`apps/paths/app/page.tsx`](../../../../apps/paths/app/page.tsx)

## What it does

No description yet.

## Entry points and pages

- Page `/` · [TypeScript file `apps/paths/app/page.tsx`](app/page~2etsx.md) · [`apps/paths/app/page.tsx`](../../../../apps/paths/app/page.tsx)

## Uses

- [folder `apps/paths/src`](src.md) · exact · 1 relation of a part inside · [`apps/paths/app/page.tsx:2`](../../../../apps/paths/app/page.tsx#L2)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__apps_paths__app["folder app"]:::this
  js_app__apps_paths__src["folder src"]
  js_app__apps_paths__app --> js_app__apps_paths__src
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__apps_paths__src["folder src"]:::outside
  subgraph js_app__apps_paths__app ["folder app"]
    js_app__apps_paths__app__page_T2etsx["TypeScript file page.tsx"]
  end
  js_app__apps_paths__app__page_T2etsx --> js_app__apps_paths__src
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `apps/paths/app/page.tsx`](app/page~2etsx.md) · Shows the terms. · uses 1, used by 0
