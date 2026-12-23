---
type: Part
title: "TypeScript file apps/shop/lib/prices.ts"
description: "Reads the prices that the website also serves."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `apps/shop`](../../apps-shop.md) › [folder `apps/shop/lib`](../lib.md) › TypeScript file `apps/shop/lib/prices.ts`

# TypeScript file `apps/shop/lib/prices.ts`

- Kind: TypeScript file
- Code: [`apps/shop/lib/prices.ts`](../../../../../apps/shop/lib/prices.ts)

## What it does

> Reads the prices that the website also serves.

## Entry points and pages

None.

## Uses

- [static folder `apps/shop/public`](../public.md) · approximate · reads `public` · [`apps/shop/lib/prices.ts:4`](../../../../../apps/shop/lib/prices.ts#L4)

## Used by

- [folder `apps/shop/app`](../app.md) · exact · 1 relation of a part inside · [`apps/shop/app/page.tsx:2`](../../../../../apps/shop/app/page.tsx#L2)

## Neighbours

```mermaid
flowchart TB
  js_app__apps_shop__lib__prices_T2ets["TypeScript file prices.ts"]:::this
  js_app__apps_shop__app["folder app"]:::outside
  js_app__apps_shop__public["static folder public"]:::outside
  js_app__apps_shop__lib__prices_T2ets -.-> js_app__apps_shop__public
  js_app__apps_shop__app --> js_app__apps_shop__lib__prices_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
