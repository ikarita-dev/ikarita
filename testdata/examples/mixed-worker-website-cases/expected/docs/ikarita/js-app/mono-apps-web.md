---
type: Part
title: "Vite website mono/apps/web"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Vite website `mono/apps/web`

# Vite website `mono/apps/web`

- Kind: Vite website
- Output: website
- Code: [`mono/apps/web/package.json`](../../../mono/apps/web/package.json)
- Tags: `react`, `vite`

## What it does

No description in the code.

Not on the map: 1 configuration file.

## Entry points and pages

- Page `index.html` · [`mono/apps/web/index.html`](../../../mono/apps/web/index.html)

## Uses

None at this level.

## Used by

- [Worker `mono/apps/worker`](mono-apps-worker.md) · exact · 1 relation of a part inside · [`mono/apps/worker/wrangler.jsonc:3`](../../../mono/apps/worker/wrangler.jsonc#L3)

## Neighbours

```mermaid
flowchart TB
  js_app__mono_apps_web("Vite website mono/apps/web · website"):::this
  js_app__mono_apps_worker("Worker mono/apps/worker · Worker")
  js_app__mono_apps_worker --> js_app__mono_apps_web
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph js_app__mono_apps_web ["Vite website mono/apps/web · website"]
    js_app__mono_apps_web__src["folder src"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `mono/apps/web/src`](mono-apps-web/src.md) · No description in the code. · uses 0, used by 0
