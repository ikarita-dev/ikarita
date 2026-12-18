---
type: Part
title: "queue consumer orders"
description: "Queue consumer."
x-ikarita-format: "1"
---

[Map](../README.md) › queue consumer `orders`

# queue consumer `orders`

- Kind: queue consumer
- Role: job
- Code: [`workers/orders/wrangler.jsonc:9`](../../../workers/orders/wrangler.jsonc#L9)

## What it does

- Queue: `orders`
- Worker: `orders`
- Wrangler file: [`workers/orders/wrangler.jsonc`](../../../workers/orders/wrangler.jsonc)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Worker `workers/orders`](../js-app/workers-orders.md) · exact · 1 relation of a part inside · [`workers/orders/wrangler.jsonc:9`](../../../workers/orders/wrangler.jsonc#L9)
- [queue `orders`](../data-store/queue-orders.md) · exact · takes messages from `orders` · [`workers/orders/wrangler.jsonc:9`](../../../workers/orders/wrangler.jsonc#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__workers_orders("Worker workers/orders")
  job__queue_consumer_orders>"queue consumer orders"]:::this
  data_store__queue_orders[("queue orders")]
  job__queue_consumer_orders --> js_app__workers_orders
  job__queue_consumer_orders --> data_store__queue_orders
  classDef this stroke-width:3px
```
