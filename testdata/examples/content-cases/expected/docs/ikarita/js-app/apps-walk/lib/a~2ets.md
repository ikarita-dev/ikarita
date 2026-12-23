---
type: Part
title: "TypeScript file apps/walk/lib/a.ts"
description: "Reads the notes; it and b.ts import each other."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `apps/walk`](../../apps-walk.md) › [folder `apps/walk/lib`](../lib.md) › TypeScript file `apps/walk/lib/a.ts`

# TypeScript file `apps/walk/lib/a.ts`

- Kind: TypeScript file
- Code: [`apps/walk/lib/a.ts`](../../../../../apps/walk/lib/a.ts)

## What it does

> Reads the notes; it and b.ts import each other.

## Entry points and pages

None.

## Uses

- [content folder `apps/walk/notes`](../../../data-store/content-folder-apps~2fwalk~2fnotes.md) · approximate · reads `apps/walk/notes` · [`apps/walk/lib/a.ts:5`](../../../../../apps/walk/lib/a.ts#L5)
- [TypeScript file `apps/walk/lib/b.ts`](b~2ets.md) · exact · import · [`apps/walk/lib/a.ts:3`](../../../../../apps/walk/lib/a.ts#L3)

## Used by

- [TypeScript file `apps/walk/lib/b.ts`](b~2ets.md) · exact · import · [`apps/walk/lib/b.ts:2`](../../../../../apps/walk/lib/b.ts#L2)

Indirect: 6 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fwalk_T2fnotes[("content folder apps/walk/notes")]:::outside
  js_app__apps_walk__lib__a_T2ets["TypeScript file a.ts"]:::this
  js_app__apps_walk__lib__b_T2ets["TypeScript file b.ts"]
  js_app__apps_walk__lib__a_T2ets -.-> data_store__content_folder_apps_T2fwalk_T2fnotes
  js_app__apps_walk__lib__a_T2ets --> js_app__apps_walk__lib__b_T2ets
  js_app__apps_walk__lib__b_T2ets --> js_app__apps_walk__lib__a_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
