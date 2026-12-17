---
type: Part
title: "folder mono/apps/worker/src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Worker `mono/apps/worker`](../mono-apps-worker.md) › folder `mono/apps/worker/src`

# folder `mono/apps/worker/src`

- Kind: folder
- Code: [`mono/apps/worker/src/index.ts`](../../../../mono/apps/worker/src/index.ts)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Vite website `mono/apps/web`](../mono-apps-web.md) · exact · 1 relation of a part inside · [`mono/apps/worker/wrangler.jsonc:3`](../../../../mono/apps/worker/wrangler.jsonc#L3)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  js_app__mono_apps_web("Vite website mono/apps/web · website"):::outside
  js_app__mono_apps_worker__src["folder src"]:::this
  js_app__mono_apps_worker__src --> js_app__mono_apps_web
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This level has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__mono_apps_web("Vite website mono/apps/web · website"):::outside
  subgraph js_app__mono_apps_worker__src ["folder src"]
    js_app__mono_apps_worker__src__index_T2ets["TypeScript file index.ts"]
  end
  js_app__mono_apps_worker__src__index_T2ets --> js_app__mono_apps_web
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `mono/apps/worker/src/index.ts`](src/index~2ets.md) · No description in the code. · uses 1, used by 0
