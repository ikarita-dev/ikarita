---
type: Part
title: "folder app/login"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `bike-workshop`](../../@root.md) › [folder `app`](../app.md) › folder `app/login`

# folder `app/login`

- Kind: folder
- Code: [`app/login/actions.ts`](../../../../../app/login/actions.ts)

## What it does

No description yet.

## Entry points and pages

- Page `/login` · [TypeScript file `app/login/page.tsx`](login/page~2etsx.md) · [`app/login/page.tsx`](../../../../../app/login/page.tsx)

## Uses

- [folder `lib`](../lib.md) · exact · 1 relation of a part inside · [`app/login/actions.ts:5`](../../../../../app/login/actions.ts#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__login["folder login"]:::this
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__app__login --> js_app___Aroot__lib
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  js_app___Aroot__lib["folder lib"]:::outside
  subgraph js_app___Aroot__app__login ["folder login"]
    js_app___Aroot__app__login__actions_T2ets["TypeScript file actions.ts"]
    js_app___Aroot__app__login__page_T2etsx["TypeScript file page.tsx"]
  end
  js_app___Aroot__app__login__actions_T2ets --> js_app___Aroot__lib
  js_app___Aroot__app__login__page_T2etsx --> js_app___Aroot__app__login__actions_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/login/page.tsx`](login/page~2etsx.md) · The login of a mechanic. · uses 1, used by 0

### Row 2

- [TypeScript file `app/login/actions.ts`](login/actions~2ets.md) · Checks the code of a mechanic and opens a session. · uses 1, used by 1
