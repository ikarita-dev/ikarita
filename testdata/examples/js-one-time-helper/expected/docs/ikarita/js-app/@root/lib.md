---
type: Part
title: "folder lib"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `shop`](../@root.md) › folder `lib`

# folder `lib`

- Kind: folder
- Code: [`lib/alone.ts`](../../../../lib/alone.ts)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [folder `app`](app.md) · exact · 1 relation of a part inside · [`app/page.tsx:1`](../../../../app/page.tsx#L1)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app["folder app"]
  js_app___Aroot__lib["folder lib"]:::this
  js_app___Aroot__app --> js_app___Aroot__lib
  classDef this stroke-width:3px
```

## Inside

This level has 3 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot__app["folder app"]:::outside
  subgraph js_app___Aroot__lib ["folder lib"]
    js_app___Aroot__lib__alone_T2ets["TypeScript file alone.ts"]
    js_app___Aroot__lib__mail_T2ets["TypeScript file mail.ts"]
    js_app___Aroot__lib__only_T2dtested_T2ets["TypeScript file only-tested.ts"]
  end
  js_app___Aroot__app --> js_app___Aroot__lib__mail_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `lib/alone.ts`](lib/alone~2ets.md) · No description in the code. · uses 0, used by 0
- [TypeScript file `lib/mail.ts`](lib/mail~2ets.md) · No description in the code. · uses 0, used by 1
- [TypeScript file `lib/only-tested.ts`](lib/only~2dtested~2ets.md) · No description in the code. · uses 0, used by 0
