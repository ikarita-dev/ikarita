---
type: Part
title: "TypeScript file app/login/actions.ts"
description: "Checks the code of a mechanic and opens a session."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Next.js app `bike-workshop`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/login`](../login.md) › TypeScript file `app/login/actions.ts`

# TypeScript file `app/login/actions.ts`

- Kind: TypeScript file
- Code: [`app/login/actions.ts`](../../../../../../app/login/actions.ts)
- Runs in: `server`

## What it does

> Checks the code of a mechanic and opens a session.

## Entry points and pages

None.

## Uses

- [folder `lib`](../../lib.md) · exact · 1 relation of a part inside · [`app/login/actions.ts:5`](../../../../../../app/login/actions.ts#L5)

## Used by

- [TypeScript file `app/login/page.tsx`](page~2etsx.md) · exact · import, calls `login` · [`app/login/page.tsx:5`](../../../../../../app/login/page.tsx#L5)

## Addresses to check

- `/login`

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app__login__actions_T2ets["TypeScript file actions.ts"]:::this
  js_app___Aroot__app__login__page_T2etsx["TypeScript file page.tsx"]
  js_app___Aroot__lib["folder lib"]:::outside
  js_app___Aroot__app__login__actions_T2ets --> js_app___Aroot__lib
  js_app___Aroot__app__login__page_T2etsx --> js_app___Aroot__app__login__actions_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
