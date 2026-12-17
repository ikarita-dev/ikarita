---
type: Part
title: "TypeScript file workers/orders/src/index.ts"
description: "The Worker of the orders: it takes each order and handles the queue."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Worker `workers/orders`](../../workers-orders.md) › [folder `workers/orders/src`](../src.md) › TypeScript file `workers/orders/src/index.ts`

# TypeScript file `workers/orders/src/index.ts`

- Kind: TypeScript file
- Code: [`workers/orders/src/index.ts`](../../../../../workers/orders/src/index.ts)

## What it does

> The Worker of the orders: it takes each order and handles the queue.

## Entry points and pages

- Worker `fetch` · [`workers/orders/src/index.ts:8`](../../../../../workers/orders/src/index.ts#L8)
- Worker `queue` · [`workers/orders/src/index.ts:13`](../../../../../workers/orders/src/index.ts#L13)

## Uses

None.

## Used by

- [queue consumer `orders`](../../../job/queue-consumer-orders.md) · exact · runs `queue` · [`workers/orders/wrangler.jsonc:9`](../../../../../workers/orders/wrangler.jsonc#L9)

## Neighbours

```mermaid
flowchart TB
  js_app__workers_orders__src__index_T2ets["TypeScript file index.ts"]:::this
  job__queue_consumer_orders>"queue consumer orders"]:::outside
  job__queue_consumer_orders --> js_app__workers_orders__src__index_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
