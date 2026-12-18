---
type: Part
title: "folder worker/src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Worker `worker`](../worker.md) › folder `worker/src`

# folder `worker/src`

- Kind: folder
- Code: [`worker/src/index.ts`](../../../../worker/src/index.ts)

## What it does

No description in the code.

## Entry points and pages

- Worker `fetch` · [TypeScript file `worker/src/index.ts`](src/index~2ets.md) · [`worker/src/index.ts:2`](../../../../worker/src/index.ts#L2)

## Uses

- [Vite website `web`](../web.md) · exact · 1 relation of a part inside · [`worker/wrangler.jsonc:4`](../../../../worker/wrangler.jsonc#L4)

## Used by

- [Vite website `web`](../web.md) · approximate · 2 relations of parts inside · [`web/src/forecast.ts:2`](../../../../web/src/forecast.ts#L2)

## Neighbours

```mermaid
flowchart TB
  js_app__web("Vite website web"):::outside
  js_app__worker__src["folder src"]:::this
  js_app__web -.-> js_app__worker__src
  js_app__worker__src --> js_app__web
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  js_app__web("Vite website web"):::outside
  subgraph js_app__worker__src ["folder src"]
    js_app__worker__src__index_T2ets["TypeScript file index.ts"]
  end
  js_app__web -.-> js_app__worker__src__index_T2ets
  js_app__worker__src__index_T2ets --> js_app__web
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `worker/src/index.ts`](src/index~2ets.md) · No description in the code. · uses 1, used by 1
