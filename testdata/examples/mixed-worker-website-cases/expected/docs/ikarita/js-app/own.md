---
type: Part
title: "Worker own"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Worker `own`

# Worker `own`

- Kind: Worker
- Output: Worker
- Code: [`own/package.json`](../../../own/package.json)
- Tags: `hono`

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 2 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph js_app__own ["Worker own · Worker"]
    js_app__own__public["folder public"]
    js_app__own__src["folder src"]
  end
  js_app__own__src --> js_app__own__public
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `own/src`](own/src.md) · No description in the code. · uses 1, used by 0

### Row 2

- [folder `own/public`](own/public.md) · No description in the code. · uses 0, used by 1
