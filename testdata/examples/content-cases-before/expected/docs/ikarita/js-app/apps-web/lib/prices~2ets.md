---
type: Part
title: "TypeScript file apps/web/lib/prices.ts"
description: "Reads the prices of the shop."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `apps/web`](../../apps-web.md) › [folder `apps/web/lib`](../lib.md) › TypeScript file `apps/web/lib/prices.ts`

# TypeScript file `apps/web/lib/prices.ts`

- Kind: TypeScript file
- Code: [`apps/web/lib/prices.ts`](../../../../../apps/web/lib/prices.ts)

## What it does

> Reads the prices of the shop.

## Entry points and pages

None.

## Uses

- [Next.js app `apps/shop`](../../apps-shop.md) · approximate · reads `public`, 1 relation of a part inside · [`apps/web/lib/prices.ts:5`](../../../../../apps/web/lib/prices.ts#L5)

## Used by

- [folder `apps/web/app`](../app.md) · exact · 1 relation of a part inside · [`apps/web/app/page.tsx:2`](../../../../../apps/web/app/page.tsx#L2)

## Neighbours

```mermaid
flowchart TB
  js_app__apps_shop("Next.js app apps/shop · website"):::outside
  js_app__apps_web__lib__prices_T2ets["TypeScript file prices.ts"]:::this
  js_app__apps_web__app["folder app"]:::outside
  js_app__apps_web__lib__prices_T2ets -.-> js_app__apps_shop
  js_app__apps_web__app --> js_app__apps_web__lib__prices_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
