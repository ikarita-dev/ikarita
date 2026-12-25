---
type: Part
title: "Proxy proxy.ts"
description: "Sends a person with no session to the login page."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `bike-workshop`](../@root.md) › Proxy `proxy.ts`

# Proxy `proxy.ts`

- Kind: Proxy
- Code: [`proxy.ts`](../../../../proxy.ts)

## What it does

> Sends a person with no session to the login page.

## Entry points and pages

None.

## Uses

- [folder `app`](app.md) · exact · 4 relations of parts inside · [`proxy.ts:9`](../../../../proxy.ts#L9)

Indirect: 6 more parts, through the parts above.

## Used by

None.

## Addresses to check

- `/bikes`, `/bikes/[id]`, `/customers`, `/customers/[id]`, `/invoices/[id]`, `/repairs`, `/repairs/[id]`, `/repairs/new`

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__proxy_T2ets["Proxy proxy.ts"]:::this
  js_app___Aroot__app["folder app"]
  js_app___Aroot__proxy_T2ets --> js_app___Aroot__app
  classDef this stroke-width:3px
```
