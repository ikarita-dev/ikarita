---
type: Part
title: "folder apps/lessons/app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `apps/lessons`](../apps-lessons.md) › folder `apps/lessons/app`

# folder `apps/lessons/app`

- Kind: folder
- Code: [`apps/lessons/app/learn/page.tsx`](../../../../apps/lessons/app/learn/page.tsx)

## What it does

No description yet.

## Entry points and pages

- Page `/learn` · [TypeScript file `apps/lessons/app/learn/page.tsx`](app/learn/page~2etsx.md) · [`apps/lessons/app/learn/page.tsx`](../../../../apps/lessons/app/learn/page.tsx)

## Uses

- [folder `apps/lessons/lib`](lib.md) · exact · 1 relation of a part inside · [`apps/lessons/app/learn/page.tsx:2`](../../../../apps/lessons/app/learn/page.tsx#L2)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__apps_lessons__app["folder app"]:::this
  js_app__apps_lessons__lib["folder lib"]
  js_app__apps_lessons__app --> js_app__apps_lessons__lib
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__apps_lessons__lib["folder lib"]:::outside
  subgraph js_app__apps_lessons__app ["folder app"]
    js_app__apps_lessons__app__learn["folder learn"]
  end
  js_app__apps_lessons__app__learn --> js_app__apps_lessons__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `apps/lessons/app/learn`](app/learn.md) · No description yet. · uses 1, used by 0
