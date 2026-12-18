---
type: Part
title: "folder app"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `shop`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/page.tsx`](../../../../app/page.tsx)

## What it does

No description in the code.

## Entry points and pages

- Page `/` · [TypeScript file `app/page.tsx`](app/page~2etsx.md) · [`app/page.tsx`](../../../../app/page.tsx)

## Uses

- [folder `lib`](lib.md) · exact · 1 relation of a part inside · [`app/page.tsx:1`](../../../../app/page.tsx#L1)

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

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot__lib["folder lib"]:::outside
  subgraph js_app___Aroot__app ["folder app"]
    js_app___Aroot__app__page_T2etsx["TypeScript file page.tsx"]
  end
  js_app___Aroot__app__page_T2etsx --> js_app___Aroot__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/page.tsx`](app/page~2etsx.md) · No description in the code. · uses 1, used by 0
