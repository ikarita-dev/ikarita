---
type: Part
title: "folder apps/web/app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `apps/web`](../apps-web.md) › folder `apps/web/app`

# folder `apps/web/app`

- Kind: folder
- Code: [`apps/web/app/page.tsx`](../../../../apps/web/app/page.tsx)

## What it does

No description yet.

## Entry points and pages

- Page `/` · [TypeScript file `apps/web/app/page.tsx`](app/page~2etsx.md) · [`apps/web/app/page.tsx`](../../../../apps/web/app/page.tsx)

## Uses

- [folder `apps/web/lib`](lib.md) · exact · 1 relation of a part inside · [`apps/web/app/page.tsx:2`](../../../../apps/web/app/page.tsx#L2)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__apps_web__app["folder app"]:::this
  js_app__apps_web__lib["folder lib"]
  js_app__apps_web__app --> js_app__apps_web__lib
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__apps_web__lib["folder lib"]:::outside
  subgraph js_app__apps_web__app ["folder app"]
    js_app__apps_web__app__page_T2etsx["TypeScript file page.tsx"]
  end
  js_app__apps_web__app__page_T2etsx --> js_app__apps_web__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `apps/web/app/page.tsx`](app/page~2etsx.md) · The prices. · uses 1, used by 0
