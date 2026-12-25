---
type: Part
title: "TypeScript file web/src/main.ts"
description: "The start of the shop website."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Vite website `web`](../../web.md) › [folder `web/src`](../src.md) › TypeScript file `web/src/main.ts`

# TypeScript file `web/src/main.ts`

- Kind: TypeScript file
- Code: [`web/src/main.ts`](../../../../../web/src/main.ts)

## What it does

> The start of the shop website.

## Entry points and pages

None.

## Uses

- [TypeScript file `web/src/mail.ts`](mail~2ets.md) · exact · import · [`web/src/main.ts:5`](../../../../../web/src/main.ts#L5)
- [TypeScript file `web/src/pay.ts`](pay~2ets.md) · exact · import · [`web/src/main.ts:3`](../../../../../web/src/main.ts#L3)
- [TypeScript file `web/src/track.ts`](track~2ets.md) · exact · import · [`web/src/main.ts:4`](../../../../../web/src/main.ts#L4)
- [payment service `Stripe`](../../../outside-service/service-stripe.md) · exact · package `@stripe/stripe-js` · [`web/src/main.ts:2`](../../../../../web/src/main.ts#L2)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__web__src__mail_T2ets["TypeScript file mail.ts"]
  js_app__web__src__main_T2ets["TypeScript file main.ts"]:::this
  js_app__web__src__pay_T2ets["TypeScript file pay.ts"]
  js_app__web__src__track_T2ets["TypeScript file track.ts"]
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  js_app__web__src__main_T2ets --> js_app__web__src__mail_T2ets
  js_app__web__src__main_T2ets --> js_app__web__src__pay_T2ets
  js_app__web__src__main_T2ets --> js_app__web__src__track_T2ets
  js_app__web__src__main_T2ets --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
