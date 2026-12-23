---
type: Part
title: "folder app/learn"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `school-web`](../../@root.md) › [folder `app`](../app.md) › folder `app/learn`

# folder `app/learn`

- Kind: folder
- Code: [`app/learn/[slug]/page.tsx`](../../../../../app/learn/%5Bslug%5D/page.tsx)

## What it does

No description in the code.

## Entry points and pages

- Page `/learn` · [TypeScript file `app/learn/page.tsx`](learn/page~2etsx.md) · [`app/learn/page.tsx`](../../../../../app/learn/page.tsx)
- Page `/learn/[slug]` · [TypeScript file `app/learn/[slug]/page.tsx`](learn/~5bslug~5d/page~2etsx.md) · [`app/learn/[slug]/page.tsx`](../../../../../app/learn/%5Bslug%5D/page.tsx)

## Uses

- [folder `lib`](../lib.md) · exact · 2 relations of parts inside · [`app/learn/[slug]/page.tsx:2`](../../../../../app/learn/%5Bslug%5D/page.tsx#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__learn["folder learn"]:::this
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__app__learn --> js_app___Aroot__lib
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  js_app___Aroot__lib["folder lib"]:::outside
  subgraph js_app___Aroot__app__learn ["folder learn"]
    js_app___Aroot__app__learn__page_T2etsx["TypeScript file page.tsx"]
    js_app___Aroot__app__learn___T5bslug_T5d["folder [slug]"]
  end
  js_app___Aroot__app__learn__page_T2etsx --> js_app___Aroot__lib
  js_app___Aroot__app__learn___T5bslug_T5d --> js_app___Aroot__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/learn/page.tsx`](learn/page~2etsx.md) · The list of the lessons. · uses 1, used by 0
- [folder `app/learn/[slug]`](learn/~5bslug~5d.md) · No description in the code. · uses 1, used by 0
