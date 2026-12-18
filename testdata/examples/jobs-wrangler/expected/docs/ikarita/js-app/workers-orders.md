---
type: Part
title: "Worker workers/orders"
description: "The Worker that takes the orders and sends them to the queue."
x-ikarita-format: "1"
---

[Map](../README.md) › Worker `workers/orders`

# Worker `workers/orders`

- Kind: Worker
- Code: [`workers/orders/package.json`](../../../workers/orders/package.json)

## What it does

The `description` in `package.json`: The Worker that takes the orders and sends them to the queue.

The doc comment:

> The Worker of the orders: it takes each order and handles the queue.

## Entry points and pages

- Worker `fetch` · [TypeScript file `workers/orders/src/index.ts`](workers-orders/src/index~2ets.md) · [`workers/orders/src/index.ts:8`](../../../workers/orders/src/index.ts#L8)
- Worker `queue` · [TypeScript file `workers/orders/src/index.ts`](workers-orders/src/index~2ets.md) · [`workers/orders/src/index.ts:13`](../../../workers/orders/src/index.ts#L13)

## Uses

None.

## Used by

- [queue consumer `orders`](../job/queue-consumer-orders.md) · exact · 1 relation of a part inside · [`workers/orders/wrangler.jsonc:9`](../../../workers/orders/wrangler.jsonc#L9)

## Neighbours

```mermaid
flowchart TB
  js_app__workers_orders("Worker workers/orders"):::this
  job__queue_consumer_orders>"queue consumer orders"]
  job__queue_consumer_orders --> js_app__workers_orders
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  job__queue_consumer_orders>"queue consumer orders"]:::outside
  subgraph js_app__workers_orders ["Worker workers/orders"]
    js_app__workers_orders__src["folder src"]
  end
  job__queue_consumer_orders --> js_app__workers_orders__src
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `workers/orders/src`](workers-orders/src.md) · The Worker of the orders: it takes each order and handles the queue. · uses 0, used by 1
