---
type: Part
title: "TypeScript file src/main.ts"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Node.js program `shop`](../../@root.md) › [folder `src`](../src.md) › TypeScript file `src/main.ts`

# TypeScript file `src/main.ts`

- Kind: TypeScript file
- Code: [`src/main.ts`](../../../../../src/main.ts)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [library `packages/a`](../../packages-a.md) · exact · 2 relations of parts inside · [`src/main.ts:2`](../../../../../src/main.ts#L2)
- [TypeScript file `src/db.ts`](db~2ets.md) · exact · import · [`src/main.ts:1`](../../../../../src/main.ts#L1)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  js_app__packages_a("library packages/a · library"):::outside
  js_app___Aroot__src__db_T2ets["TypeScript file db.ts"]
  js_app___Aroot__src__main_T2ets["TypeScript file main.ts"]:::this
  js_app___Aroot__src__main_T2ets --> js_app__packages_a
  js_app___Aroot__src__main_T2ets --> js_app___Aroot__src__db_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
