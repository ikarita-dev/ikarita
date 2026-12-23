---
type: Part
title: "static folder apps/shop/public"
description: "Static folder: files `1 .json`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `apps/shop`](../apps-shop.md) › static folder `apps/shop/public`

# static folder `apps/shop/public`

- Kind: static folder
- Code: [`apps/shop/public/`](../../../../apps/shop/public/)

## What it does

- Files: `1 .json`
- Folders: `data`
- Served at: `/`

## Entry points and pages

None.

## Uses

None.

## Used by

- [Next.js app `apps/web`](../apps-web.md) · approximate · reads `public`, 1 relation of a part inside · [`apps/web/lib/prices.ts:5`](../../../../apps/web/lib/prices.ts#L5)
- [folder `apps/shop/lib`](lib.md) · approximate · reads `public`, 1 relation of a part inside · [`apps/shop/lib/prices.ts:4`](../../../../apps/shop/lib/prices.ts#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  js_app__apps_web("Next.js app apps/web · website"):::outside
  js_app__apps_shop__lib["folder lib"]
  js_app__apps_shop__public["static folder public"]:::this
  js_app__apps_web -.-> js_app__apps_shop__public
  js_app__apps_shop__lib -.-> js_app__apps_shop__public
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
