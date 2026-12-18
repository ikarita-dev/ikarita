---
type: Part
title: "TypeScript file web/src/list.ts"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Vite website `web`](../../web.md) › [folder `web/src`](../src.md) › TypeScript file `web/src/list.ts`

# TypeScript file `web/src/list.ts`

- Kind: TypeScript file
- Code: [`web/src/list.ts`](../../../../../web/src/list.ts)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Worker `worker`](../../worker.md) · approximate · 1 relation of a part inside · [`web/src/list.ts:2`](../../../../../web/src/list.ts#L2)

## Used by

- [TypeScript file `web/src/main.ts`](main~2ets.md) · exact · import · [`web/src/main.ts:2`](../../../../../web/src/main.ts#L2)

## Neighbours

```mermaid
flowchart TB
  js_app__worker("Worker worker"):::outside
  js_app__web__src__list_T2ets["TypeScript file list.ts"]:::this
  js_app__web__src__main_T2ets["TypeScript file main.ts"]
  js_app__web__src__list_T2ets -.-> js_app__worker
  js_app__web__src__main_T2ets --> js_app__web__src__list_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
