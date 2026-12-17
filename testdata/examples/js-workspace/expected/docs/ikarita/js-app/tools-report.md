---
type: Part
title: "Node.js program tools/report"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Node.js program `tools/report`

# Node.js program `tools/report`

- Kind: Node.js program
- Output: binary
- Code: [`tools/report/package.json`](../../../tools/report/package.json)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [library `packages/money`](packages-money.md) · exact · 1 relation of a part inside · [`tools/report/main.mjs:1`](../../../tools/report/main.mjs#L1)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  js_app__packages_money("library packages/money · library")
  js_app__tools_report("Node.js program tools/report · binary"):::this
  js_app__tools_report --> js_app__packages_money
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__packages_money("library packages/money · library"):::outside
  subgraph js_app__tools_report ["Node.js program tools/report · binary"]
    js_app__tools_report__main_T2emjs["JavaScript file main.mjs"]
  end
  js_app__tools_report__main_T2emjs --> js_app__packages_money
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `tools/report/main.mjs`](tools-report/main~2emjs.md) · No description in the code. · uses 1, used by 0
