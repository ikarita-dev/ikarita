---
type: Part
title: "folder packages/money/src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [library `packages/money`](../packages-money.md) › folder `packages/money/src`

# folder `packages/money/src`

- Kind: folder
- Code: [`packages/money/src/index.ts`](../../../../packages/money/src/index.ts)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [Next.js app `apps/web`](../apps-web.md) · exact · 2 relations of parts inside · [`apps/web/app/page.tsx:1`](../../../../apps/web/app/page.tsx#L1)

## Neighbours

```mermaid
flowchart TB
  js_app__apps_web("Next.js app apps/web · website"):::outside
  js_app__packages_money__src["folder src"]:::this
  js_app__apps_web --> js_app__packages_money__src
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This level has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  js_app__apps_web("Next.js app apps/web · website"):::outside
  subgraph js_app__packages_money__src ["folder src"]
    js_app__packages_money__src__index_T2ets["TypeScript file index.ts"]
    js_app__packages_money__src__types_T2ets["TypeScript file types.ts"]
  end
  js_app__apps_web --> js_app__packages_money__src__index_T2ets
  js_app__apps_web --> js_app__packages_money__src__types_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `packages/money/src/index.ts`](src/index~2ets.md) · No description in the code. · uses 0, used by 1
- [TypeScript file `packages/money/src/types.ts`](src/types~2ets.md) · No description in the code. · uses 0, used by 1
