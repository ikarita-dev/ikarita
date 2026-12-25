---
type: Part
title: "TypeScript file lib/payments.ts"
description: "The payment of an invoice with Stripe."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Next.js app `bike-workshop`](../../@root.md) › [folder `lib`](../lib.md) › TypeScript file `lib/payments.ts`

# TypeScript file `lib/payments.ts`

- Kind: TypeScript file
- Code: [`lib/payments.ts`](../../../../../lib/payments.ts)

## What it does

> The payment of an invoice with Stripe.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · package `postgres` · [`lib/payments.ts:7`](../../../../../lib/payments.ts#L7)
- [payment service `Stripe`](../../../outside-service/service-stripe.md) · exact · package `stripe` · [`lib/payments.ts:2`](../../../../../lib/payments.ts#L2)

## Used by

- [folder `app`](../app.md) · exact · 2 relations of parts inside · [`app/api/payments/route.ts:3`](../../../../../app/api/payments/route.ts#L3)

## Addresses to check

- `/api/payments`, `/invoices/[id]`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app___Aroot__lib__payments_T2ets["TypeScript file payments.ts"]:::this
  js_app___Aroot__app["folder app"]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  js_app___Aroot__lib__payments_T2ets --> data_store__database_postgresql
  js_app___Aroot__lib__payments_T2ets --> outside_service__service_stripe
  js_app___Aroot__app --> js_app___Aroot__lib__payments_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
