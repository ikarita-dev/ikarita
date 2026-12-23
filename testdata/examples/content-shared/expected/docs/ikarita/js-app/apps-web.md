---
type: Part
title: "Next.js app apps/web"
description: "The website of the school."
x-ikarita-format: "1"
---

[Map](../README.md) › Next.js app `apps/web`

# Next.js app `apps/web`

- Kind: Next.js app
- Output: website
- Code: [`apps/web/package.json`](../../../apps/web/package.json)
- Tags: `next`

## What it does

The `description` in `package.json`: The website of the school.

## Entry points and pages

- Page `/learn` · [TypeScript file `apps/web/app/learn/page.tsx`](apps-web/app/learn/page~2etsx.md) · [`apps/web/app/learn/page.tsx`](../../../apps/web/app/learn/page.tsx)

## Uses

- [library `packages/lessons`](packages-lessons.md) · exact · package dependency, and 1 relation of a part inside · [`apps/web/package.json:6`](../../../apps/web/package.json#L6)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__apps_web("Next.js app apps/web · website"):::this
  js_app__packages_lessons("library packages/lessons")
  js_app__apps_web --> js_app__packages_lessons
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__packages_lessons("library packages/lessons"):::outside
  subgraph js_app__apps_web ["Next.js app apps/web · website"]
    js_app__apps_web__app["folder app"]
  end
  js_app__apps_web__app --> js_app__packages_lessons
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `apps/web/app`](apps-web/app.md) · No description yet. · uses 1, used by 0
