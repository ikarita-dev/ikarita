---
type: Part
title: "TypeScript file apps/walk/lib/b.ts"
description: "The second file of the cycle."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `apps/walk`](../../apps-walk.md) › [folder `apps/walk/lib`](../lib.md) › TypeScript file `apps/walk/lib/b.ts`

# TypeScript file `apps/walk/lib/b.ts`

- Kind: TypeScript file
- Code: [`apps/walk/lib/b.ts`](../../../../../apps/walk/lib/b.ts)

## What it does

> The second file of the cycle.

## Entry points and pages

None.

## Uses

- [TypeScript file `apps/walk/lib/a.ts`](a~2ets.md) · exact · import · [`apps/walk/lib/b.ts:2`](../../../../../apps/walk/lib/b.ts#L2)

Indirect: 1 more part, through the parts above.

## Used by

- [TypeScript file `apps/walk/lib/a.ts`](a~2ets.md) · exact · import · [`apps/walk/lib/a.ts:3`](../../../../../apps/walk/lib/a.ts#L3)
- [TypeScript file `apps/walk/lib/s2.ts`](s2~2ets.md) · exact · import · [`apps/walk/lib/s2.ts:2`](../../../../../apps/walk/lib/s2.ts#L2)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  js_app__apps_walk__lib__a_T2ets["TypeScript file a.ts"]
  js_app__apps_walk__lib__b_T2ets["TypeScript file b.ts"]:::this
  js_app__apps_walk__lib__s2_T2ets["TypeScript file s2.ts"]
  js_app__apps_walk__lib__a_T2ets --> js_app__apps_walk__lib__b_T2ets
  js_app__apps_walk__lib__b_T2ets --> js_app__apps_walk__lib__a_T2ets
  js_app__apps_walk__lib__s2_T2ets --> js_app__apps_walk__lib__b_T2ets
  classDef this stroke-width:3px
```
