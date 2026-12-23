---
type: Part
title: "folder apps/web/app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `apps/web`](../apps-web.md) › folder `apps/web/app`

# folder `apps/web/app`

- Kind: folder
- Code: [`apps/web/app/learn/page.tsx`](../../../../apps/web/app/learn/page.tsx)

## What it does

No description yet.

## Entry points and pages

- Page `/learn` · [TypeScript file `apps/web/app/learn/page.tsx`](app/learn/page~2etsx.md) · [`apps/web/app/learn/page.tsx`](../../../../apps/web/app/learn/page.tsx)

## Uses

- [library `packages/lessons`](../packages-lessons.md) · exact · 1 relation of a part inside · [`apps/web/app/learn/page.tsx:2`](../../../../apps/web/app/learn/page.tsx#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__packages_lessons("library packages/lessons"):::outside
  js_app__apps_web__app["folder app"]:::this
  js_app__apps_web__app --> js_app__packages_lessons
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__packages_lessons("library packages/lessons"):::outside
  subgraph js_app__apps_web__app ["folder app"]
    js_app__apps_web__app__learn["folder learn"]
  end
  js_app__apps_web__app__learn --> js_app__packages_lessons
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `apps/web/app/learn`](app/learn.md) · No description yet. · uses 1, used by 0
