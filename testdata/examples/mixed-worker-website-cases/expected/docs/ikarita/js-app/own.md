---
type: Part
title: "Worker own"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Worker `own`

# Worker `own`

- Kind: Worker
- Code: [`own/package.json`](../../../own/package.json)
- Tags: `hono`

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 2 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph js_app__own ["Worker own"]
    js_app__own__src["folder src"]
    js_app__own__public["static folder public"]
  end
  js_app__own__src --> js_app__own__public
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `own/src`](own/src.md) · No description yet. · uses 1, used by 0

### Row 2

- [static folder `own/public`](own/public.md) · Static folder: files `1 .css`. · uses 0, used by 1
