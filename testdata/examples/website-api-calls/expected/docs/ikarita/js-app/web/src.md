---
type: Part
title: "folder web/src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Vite website `web`](../web.md) › folder `web/src`

# folder `web/src`

- Kind: folder
- Code: [`web/src/admin.ts`](../../../../web/src/admin.ts)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Worker `worker`](../worker.md) · approximate · 2 relations of parts inside · [`web/src/forecast.ts:2`](../../../../web/src/forecast.ts#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__worker("Worker worker"):::outside
  js_app__web__src["folder src"]:::this
  js_app__web__src -.-> js_app__worker
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 5 parts inside, 1 related part outside and 6 relations.

```mermaid
flowchart TB
  js_app__worker("Worker worker"):::outside
  subgraph js_app__web__src ["folder src"]
    js_app__web__src__admin_T2ets["TypeScript file admin.ts"]
    js_app__web__src__cdn_T2ets["TypeScript file cdn.ts"]
    js_app__web__src__forecast_T2ets["TypeScript file forecast.ts"]
    js_app__web__src__list_T2ets["TypeScript file list.ts"]
    js_app__web__src__main_T2ets["TypeScript file main.ts"]
  end
  js_app__web__src__forecast_T2ets -.-> js_app__worker
  js_app__web__src__list_T2ets -.-> js_app__worker
  js_app__web__src__main_T2ets --> js_app__web__src__admin_T2ets
  js_app__web__src__main_T2ets --> js_app__web__src__cdn_T2ets
  js_app__web__src__main_T2ets --> js_app__web__src__forecast_T2ets
  js_app__web__src__main_T2ets --> js_app__web__src__list_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `web/src/main.ts`](src/main~2ets.md) · No description in the code. · uses 4, used by 0

### Row 2

- [TypeScript file `web/src/admin.ts`](src/admin~2ets.md) · No description in the code. · uses 0, used by 1
- [TypeScript file `web/src/cdn.ts`](src/cdn~2ets.md) · No description in the code. · uses 0, used by 1
- [TypeScript file `web/src/forecast.ts`](src/forecast~2ets.md) · No description in the code. · uses 1, used by 1
- [TypeScript file `web/src/list.ts`](src/list~2ets.md) · No description in the code. · uses 1, used by 1
