---
type: Part
title: "TypeScript file app/repairs/new/actions.ts"
description: "Starts a repair."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Next.js app `bike-workshop`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/repairs`](../../repairs.md) › [folder `app/repairs/new`](../new.md) › TypeScript file `app/repairs/new/actions.ts`

# TypeScript file `app/repairs/new/actions.ts`

- Kind: TypeScript file
- Code: [`app/repairs/new/actions.ts`](../../../../../../../app/repairs/new/actions.ts)
- Runs in: `server`

## What it does

> Starts a repair.

## Entry points and pages

None.

## Uses

- [folder `db`](../../../db.md) · exact · 1 relation of a part inside · [`app/repairs/new/actions.ts:5`](../../../../../../../app/repairs/new/actions.ts#L5)

## Used by

- [TypeScript file `app/repairs/new/page.tsx`](page~2etsx.md) · exact · import · [`app/repairs/new/page.tsx:4`](../../../../../../../app/repairs/new/page.tsx#L4)
- [folder `components`](../../../components.md) · approximate · 1 relation of a part inside · [`app/repairs/new/page.tsx:7`](../../../../../../../app/repairs/new/page.tsx#L7)

## Addresses to check

- `/repairs/new`

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__repairs__new__actions_T2ets["TypeScript file actions.ts"]:::this
  js_app___Aroot__app__repairs__new__page_T2etsx["TypeScript file page.tsx"]
  js_app___Aroot__components["folder components"]:::outside
  js_app___Aroot__db["folder db"]:::outside
  js_app___Aroot__app__repairs__new__actions_T2ets --> js_app___Aroot__db
  js_app___Aroot__app__repairs__new__page_T2etsx --> js_app___Aroot__app__repairs__new__actions_T2ets
  js_app___Aroot__components -.-> js_app___Aroot__app__repairs__new__actions_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
