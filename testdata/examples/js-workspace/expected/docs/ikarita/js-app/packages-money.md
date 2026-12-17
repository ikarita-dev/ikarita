---
type: Part
title: "library packages/money"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › library `packages/money`

# library `packages/money`

- Kind: library
- Output: library
- Code: [`packages/money/package.json`](../../../packages/money/package.json)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [Next.js app `apps/web`](apps-web.md) · exact · package dependency, and 2 relations of parts inside · [`apps/web/package.json:5`](../../../apps/web/package.json#L5)
- [Node.js program `tools/report`](tools-report.md) · exact · 1 relation of a part inside · [`tools/report/main.mjs:1`](../../../tools/report/main.mjs#L1)

## Neighbours

```mermaid
flowchart TB
  js_app__apps_web("Next.js app apps/web · website")
  js_app__packages_money("library packages/money · library"):::this
  js_app__tools_report("Node.js program tools/report · binary")
  js_app__apps_web --> js_app__packages_money
  js_app__tools_report --> js_app__packages_money
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__apps_web("Next.js app apps/web · website"):::outside
  subgraph js_app__packages_money ["library packages/money · library"]
    js_app__packages_money__src["folder src"]
  end
  js_app__apps_web --> js_app__packages_money__src
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `packages/money/src`](packages-money/src.md) · No description in the code. · uses 0, used by 1
