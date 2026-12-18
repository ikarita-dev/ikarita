---
type: Part
title: "folder apps/web/app"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `apps/web`](../apps-web.md) › folder `apps/web/app`

# folder `apps/web/app`

- Kind: folder
- Code: [`apps/web/app/page.tsx`](../../../../apps/web/app/page.tsx)

## What it does

No description in the code.

## Entry points and pages

- Page `/` · [TypeScript file `apps/web/app/page.tsx`](app/page~2etsx.md) · [`apps/web/app/page.tsx`](../../../../apps/web/app/page.tsx)

## Uses

- [library `packages/money`](../packages-money.md) · exact · 2 relations of parts inside · [`apps/web/app/page.tsx:1`](../../../../apps/web/app/page.tsx#L1)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__packages_money("library packages/money"):::outside
  js_app__apps_web__app["folder app"]:::this
  js_app__apps_web__app --> js_app__packages_money
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__packages_money("library packages/money"):::outside
  subgraph js_app__apps_web__app ["folder app"]
    js_app__apps_web__app__page_T2etsx["TypeScript file page.tsx"]
  end
  js_app__apps_web__app__page_T2etsx --> js_app__packages_money
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `apps/web/app/page.tsx`](app/page~2etsx.md) · No description in the code. · uses 1, used by 0
