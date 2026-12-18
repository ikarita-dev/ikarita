---
type: Part
title: "TypeScript file worker/src/index.ts"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Worker `worker`](../../worker.md) › [folder `worker/src`](../src.md) › TypeScript file `worker/src/index.ts`

# TypeScript file `worker/src/index.ts`

- Kind: TypeScript file
- Code: [`worker/src/index.ts`](../../../../../worker/src/index.ts)

## What it does

No description in the code.

## Entry points and pages

- Worker `fetch` · [`worker/src/index.ts:2`](../../../../../worker/src/index.ts#L2)

## Uses

- [Vite website `web`](../../web.md) · exact · serves `../web/dist` · [`worker/wrangler.jsonc:4`](../../../../../worker/wrangler.jsonc#L4)

## Used by

- [Vite website `web`](../../web.md) · approximate · 2 relations of parts inside · [`web/src/forecast.ts:2`](../../../../../web/src/forecast.ts#L2)

## Neighbours

```mermaid
flowchart TB
  js_app__web("Vite website web"):::outside
  js_app__worker__src__index_T2ets["TypeScript file index.ts"]:::this
  js_app__web -.-> js_app__worker__src__index_T2ets
  js_app__worker__src__index_T2ets --> js_app__web
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
