---
type: Part
title: "Worker mono/apps/worker"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Worker `mono/apps/worker`

# Worker `mono/apps/worker`

- Kind: Worker
- Output: Worker
- Code: [`mono/apps/worker/package.json`](../../../mono/apps/worker/package.json)
- Tags: `hono`

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Vite website `mono/apps/web`](mono-apps-web.md) · exact · 1 relation of a part inside · [`mono/apps/worker/wrangler.jsonc:3`](../../../mono/apps/worker/wrangler.jsonc#L3)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  js_app__mono_apps_web("Vite website mono/apps/web · website")
  js_app__mono_apps_worker("Worker mono/apps/worker · Worker"):::this
  js_app__mono_apps_worker --> js_app__mono_apps_web
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__mono_apps_web("Vite website mono/apps/web · website"):::outside
  subgraph js_app__mono_apps_worker ["Worker mono/apps/worker · Worker"]
    js_app__mono_apps_worker__src["folder src"]
  end
  js_app__mono_apps_worker__src --> js_app__mono_apps_web
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `mono/apps/worker/src`](mono-apps-worker/src.md) · No description in the code. · uses 1, used by 0
