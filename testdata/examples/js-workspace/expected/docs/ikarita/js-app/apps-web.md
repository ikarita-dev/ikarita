---
type: Part
title: "Next.js app apps/web"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Next.js app `apps/web`

# Next.js app `apps/web`

- Kind: Next.js app
- Output: website
- Code: [`apps/web/package.json`](../../../apps/web/package.json)
- Tags: `next`

## What it does

No description in the code.

## Entry points and pages

- Page `/` · [TypeScript file `apps/web/app/page.tsx`](apps-web/app/page~2etsx.md) · [`apps/web/app/page.tsx`](../../../apps/web/app/page.tsx)

## Uses

- [library `packages/money`](packages-money.md) · exact · package dependency, and 2 relations of parts inside · [`apps/web/package.json:5`](../../../apps/web/package.json#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__apps_web("Next.js app apps/web · website"):::this
  js_app__packages_money("library packages/money")
  js_app__apps_web --> js_app__packages_money
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__packages_money("library packages/money"):::outside
  subgraph js_app__apps_web ["Next.js app apps/web · website"]
    js_app__apps_web__app["folder app"]
  end
  js_app__apps_web__app --> js_app__packages_money
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `apps/web/app`](apps-web/app.md) · No description in the code. · uses 1, used by 0
