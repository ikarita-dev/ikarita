---
type: Part
title: "folder app"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `school-web`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/api/search/route.ts`](../../../../app/api/search/route.ts)

## What it does

No description in the code.

## Entry points and pages

- REST `GET /api/search` · [TypeScript file `app/api/search/route.ts`](app/api/search/route~2ets.md) · [`app/api/search/route.ts:4`](../../../../app/api/search/route.ts#L4)
- Page `/` · [TypeScript file `app/page.tsx`](app/page~2etsx.md) · [`app/page.tsx`](../../../../app/page.tsx)
- Page `/learn` · [TypeScript file `app/learn/page.tsx`](app/learn/page~2etsx.md) · [`app/learn/page.tsx`](../../../../app/learn/page.tsx)
- Page `/learn/[slug]` · [TypeScript file `app/learn/[slug]/page.tsx`](app/learn/~5bslug~5d/page~2etsx.md) · [`app/learn/[slug]/page.tsx`](../../../../app/learn/%5Bslug%5D/page.tsx)

## Uses

- [folder `lib`](lib.md) · exact · 3 relations of parts inside · [`app/api/search/route.ts:2`](../../../../app/api/search/route.ts#L2)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app["folder app"]:::this
  js_app___Aroot__lib["folder lib"]
  js_app___Aroot__app --> js_app___Aroot__lib
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  js_app___Aroot__lib["folder lib"]:::outside
  subgraph js_app___Aroot__app ["folder app"]
    js_app___Aroot__app__page_T2etsx["TypeScript file page.tsx"]
    js_app___Aroot__app__api["folder api"]
    js_app___Aroot__app__learn["folder learn"]
  end
  js_app___Aroot__app__api --> js_app___Aroot__lib
  js_app___Aroot__app__learn --> js_app___Aroot__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/page.tsx`](app/page~2etsx.md) · The home page. · uses 0, used by 0
- [folder `app/api`](app/api.md) · No description in the code. · uses 1, used by 0
- [folder `app/learn`](app/learn.md) · No description in the code. · uses 1, used by 0
