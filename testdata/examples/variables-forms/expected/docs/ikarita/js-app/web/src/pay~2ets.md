---
type: Part
title: "TypeScript file web/src/pay.ts"
description: "Uses the payment service."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [library `web`](../../web.md) › [folder `web/src`](../src.md) › TypeScript file `web/src/pay.ts`

# TypeScript file `web/src/pay.ts`

- Kind: TypeScript file
- Code: [`web/src/pay.ts`](../../../../../web/src/pay.ts)

## What it does

> Uses the payment service.

## Entry points and pages

None.

## Uses

- [payment service `Stripe`](../../../outside-service/service-stripe.md) · exact · package `stripe` · [`web/src/pay.ts:2`](../../../../../web/src/pay.ts#L2)

## Used by

- [TypeScript file `web/src/index.ts`](index~2ets.md) · exact · import · [`web/src/index.ts:2`](../../../../../web/src/index.ts#L2)

## Neighbours

```mermaid
flowchart TB
  js_app__web__src__index_T2ets["TypeScript file index.ts"]
  js_app__web__src__pay_T2ets["TypeScript file pay.ts"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  js_app__web__src__index_T2ets --> js_app__web__src__pay_T2ets
  js_app__web__src__pay_T2ets --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
