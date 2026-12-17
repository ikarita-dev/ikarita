---
type: Part
title: "TypeScript file web/src/pay.ts"
description: "Takes the payment of an order."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Vite website `web`](../../web.md) › [folder `web/src`](../src.md) › TypeScript file `web/src/pay.ts`

# TypeScript file `web/src/pay.ts`

- Kind: TypeScript file
- Code: [`web/src/pay.ts`](../../../../../web/src/pay.ts)

## What it does

> Takes the payment of an order.

## Entry points and pages

None.

## Uses

- [payment service `Stripe`](../../../outside-service/service-stripe.md) · exact · package `stripe` · [`web/src/pay.ts:2`](../../../../../web/src/pay.ts#L2)

## Used by

- [TypeScript file `web/src/main.ts`](main~2ets.md) · exact · import · [`web/src/main.ts:3`](../../../../../web/src/main.ts#L3)

## Neighbours

```mermaid
flowchart TB
  js_app__web__src__main_T2ets["TypeScript file main.ts"]
  js_app__web__src__pay_T2ets["TypeScript file pay.ts"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  js_app__web__src__main_T2ets --> js_app__web__src__pay_T2ets
  js_app__web__src__pay_T2ets --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
