---
type: Part
title: "folder app/repairs/new"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Next.js app `bike-workshop`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/repairs`](../repairs.md) › folder `app/repairs/new`

# folder `app/repairs/new`

- Kind: folder
- Code: [`app/repairs/new/actions.ts`](../../../../../../app/repairs/new/actions.ts)

## What it does

No description yet.

## Entry points and pages

- Page `/repairs/new` · [TypeScript file `app/repairs/new/page.tsx`](new/page~2etsx.md) · [`app/repairs/new/page.tsx`](../../../../../../app/repairs/new/page.tsx)

## Uses

- [folder `components`](../../components.md) · exact · 1 relation of a part inside · [`app/repairs/new/page.tsx:2`](../../../../../../app/repairs/new/page.tsx#L2)
- [folder `db`](../../db.md) · exact · 2 relations of parts inside · [`app/repairs/new/actions.ts:5`](../../../../../../app/repairs/new/actions.ts#L5)

## Used by

- [folder `components`](../../components.md) · approximate · 1 relation of a part inside · [`app/repairs/new/page.tsx:7`](../../../../../../app/repairs/new/page.tsx#L7)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__repairs__new["folder new"]:::this
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__app__repairs__new --> js_app___Aroot__components
  js_app___Aroot__app__repairs__new --> js_app___Aroot__db
  js_app___Aroot__components -.-> js_app___Aroot__app__repairs__new
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 5 relations.

```mermaid
flowchart TB
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  subgraph js_app___Aroot__app__repairs__new ["folder new"]
    js_app___Aroot__app__repairs__new__actions_T2ets["TypeScript file actions.ts"]
    js_app___Aroot__app__repairs__new__page_T2etsx["TypeScript file page.tsx"]
  end
  js_app___Aroot__app__repairs__new__actions_T2ets --> js_app___Aroot__db
  js_app___Aroot__app__repairs__new__page_T2etsx --> js_app___Aroot__app__repairs__new__actions_T2ets
  js_app___Aroot__app__repairs__new__page_T2etsx --> js_app___Aroot__components
  js_app___Aroot__app__repairs__new__page_T2etsx --> js_app___Aroot__db
  js_app___Aroot__components -.-> js_app___Aroot__app__repairs__new__actions_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/repairs/new/page.tsx`](new/page~2etsx.md) · The form for a new repair. · uses 3, used by 0

### Row 2

- [TypeScript file `app/repairs/new/actions.ts`](new/actions~2ets.md) · Starts a repair. · uses 1, used by 2
