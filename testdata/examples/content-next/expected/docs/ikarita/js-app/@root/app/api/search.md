---
type: Part
title: "folder app/api/search"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Next.js app `school-web`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/api`](../api.md) › folder `app/api/search`

# folder `app/api/search`

- Kind: folder
- Code: [`app/api/search/route.ts`](../../../../../../app/api/search/route.ts)

## What it does

No description in the code.

## Entry points and pages

- REST `GET /api/search` · [TypeScript file `app/api/search/route.ts`](search/route~2ets.md) · [`app/api/search/route.ts:4`](../../../../../../app/api/search/route.ts#L4)

## Uses

- [folder `lib`](../../lib.md) · exact · 1 relation of a part inside · [`app/api/search/route.ts:2`](../../../../../../app/api/search/route.ts#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__api__search["folder search"]:::this
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__app__api__search --> js_app___Aroot__lib
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot__lib["folder lib"]:::outside
  subgraph js_app___Aroot__app__api__search ["folder search"]
    js_app___Aroot__app__api__search__route_T2ets["TypeScript file route.ts"]
  end
  js_app___Aroot__app__api__search__route_T2ets --> js_app___Aroot__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/api/search/route.ts`](search/route~2ets.md) · Finds a lesson by a word. · uses 1, used by 0
