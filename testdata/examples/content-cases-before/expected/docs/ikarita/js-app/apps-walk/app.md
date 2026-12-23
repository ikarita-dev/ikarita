---
type: Part
title: "folder apps/walk/app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `apps/walk`](../apps-walk.md) › folder `apps/walk/app`

# folder `apps/walk/app`

- Kind: folder
- Code: [`apps/walk/app/far/page.tsx`](../../../../apps/walk/app/far/page.tsx)

## What it does

No description yet.

## Entry points and pages

- Page `/far` · [TypeScript file `apps/walk/app/far/page.tsx`](app/far/page~2etsx.md) · [`apps/walk/app/far/page.tsx`](../../../../apps/walk/app/far/page.tsx)

## Uses

- [folder `apps/walk/lib`](lib.md) · exact · 1 relation of a part inside · [`apps/walk/app/far/page.tsx:2`](../../../../apps/walk/app/far/page.tsx#L2)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__apps_walk__app["folder app"]:::this
  js_app__apps_walk__lib["folder lib"]
  js_app__apps_walk__app --> js_app__apps_walk__lib
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__apps_walk__lib["folder lib"]:::outside
  subgraph js_app__apps_walk__app ["folder app"]
    js_app__apps_walk__app__far["folder far"]
  end
  js_app__apps_walk__app__far --> js_app__apps_walk__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `apps/walk/app/far`](app/far.md) · No description yet. · uses 1, used by 0
