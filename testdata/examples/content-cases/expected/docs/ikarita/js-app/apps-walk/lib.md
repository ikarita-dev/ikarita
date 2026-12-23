---
type: Part
title: "folder apps/walk/lib"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `apps/walk`](../apps-walk.md) › folder `apps/walk/lib`

# folder `apps/walk/lib`

- Kind: folder
- Code: [`apps/walk/lib/a.ts`](../../../../apps/walk/lib/a.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [content folder `apps/walk/notes`](../../data-store/content-folder-apps~2fwalk~2fnotes.md) · approximate · reads `apps/walk/notes`, 1 relation of a part inside · [`apps/walk/lib/a.ts:5`](../../../../apps/walk/lib/a.ts#L5)

## Used by

- [folder `apps/walk/app`](app.md) · exact · 1 relation of a part inside · [`apps/walk/app/far/page.tsx:2`](../../../../apps/walk/app/far/page.tsx#L2)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fwalk_T2fnotes[("content folder apps/walk/notes")]:::outside
  js_app__apps_walk__app["folder app"]
  js_app__apps_walk__lib["folder lib"]:::this
  js_app__apps_walk__app --> js_app__apps_walk__lib
  js_app__apps_walk__lib -.-> data_store__content_folder_apps_T2fwalk_T2fnotes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 7 parts inside, 2 related parts outside and 9 relations.

```mermaid
flowchart TB
  data_store__content_folder_apps_T2fwalk_T2fnotes[("content folder apps/walk/notes")]:::outside
  js_app__apps_walk__app["folder app"]:::outside
  subgraph js_app__apps_walk__lib ["folder lib"]
    js_app__apps_walk__lib__a_T2ets["TypeScript file a.ts"]
    js_app__apps_walk__lib__b_T2ets["TypeScript file b.ts"]
    js_app__apps_walk__lib__s2_T2ets["TypeScript file s2.ts"]
    js_app__apps_walk__lib__s3_T2ets["TypeScript file s3.ts"]
    js_app__apps_walk__lib__s4_T2ets["TypeScript file s4.ts"]
    js_app__apps_walk__lib__s5_T2ets["TypeScript file s5.ts"]
    js_app__apps_walk__lib__s6_T2ets["TypeScript file s6.ts"]
  end
  js_app__apps_walk__lib__a_T2ets -.-> data_store__content_folder_apps_T2fwalk_T2fnotes
  js_app__apps_walk__lib__a_T2ets --> js_app__apps_walk__lib__b_T2ets
  js_app__apps_walk__lib__b_T2ets --> js_app__apps_walk__lib__a_T2ets
  js_app__apps_walk__lib__s2_T2ets --> js_app__apps_walk__lib__b_T2ets
  js_app__apps_walk__lib__s3_T2ets --> js_app__apps_walk__lib__s2_T2ets
  js_app__apps_walk__lib__s4_T2ets --> js_app__apps_walk__lib__s3_T2ets
  js_app__apps_walk__lib__s5_T2ets --> js_app__apps_walk__lib__s4_T2ets
  js_app__apps_walk__lib__s6_T2ets --> js_app__apps_walk__lib__s5_T2ets
  js_app__apps_walk__app --> js_app__apps_walk__lib__s6_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `apps/walk/lib/s6.ts`](lib/s6~2ets.md) · Step 6 to the far page. · uses 1, used by 1

### Row 2

- [TypeScript file `apps/walk/lib/s5.ts`](lib/s5~2ets.md) · Step 5 to the far page. · uses 1, used by 1

### Row 3

- [TypeScript file `apps/walk/lib/s3.ts`](lib/s3~2ets.md) · Step 3 to the far page. · uses 1, used by 1
- [TypeScript file `apps/walk/lib/s4.ts`](lib/s4~2ets.md) · Step 4 to the far page. · uses 1, used by 1

### Row 4

- [TypeScript file `apps/walk/lib/a.ts`](lib/a~2ets.md) · Reads the notes; it and b.ts import each other. · uses 2, used by 1
- [TypeScript file `apps/walk/lib/b.ts`](lib/b~2ets.md) · The second file of the cycle. · uses 1, used by 2
- [TypeScript file `apps/walk/lib/s2.ts`](lib/s2~2ets.md) · Step 2 to the far page. · uses 1, used by 1
