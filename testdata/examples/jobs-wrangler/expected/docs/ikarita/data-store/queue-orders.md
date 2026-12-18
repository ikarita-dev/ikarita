---
type: Part
title: "queue orders"
description: "Queue: binding `ORDERS`, queue name `orders`."
x-ikarita-format: "1"
---

[Map](../README.md) › queue `orders`

# queue `orders`

- Kind: queue
- Code: [`workers/orders/wrangler.jsonc:8`](../../../workers/orders/wrangler.jsonc#L8)

## Used for

- [queue consumer `orders`](../job/queue-consumer-orders.md): Queue consumer. Takes messages from `orders`.

## What it does

- Binding: `ORDERS`
- Queue name: `orders`
- Producer: `orders`
- Consumer: `orders`
- Worker: `orders`
- Wrangler file: [`workers/orders/wrangler.jsonc`](../../../workers/orders/wrangler.jsonc)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [queue consumer `orders`](../job/queue-consumer-orders.md) · exact · takes messages from `orders` · [`workers/orders/wrangler.jsonc:9`](../../../workers/orders/wrangler.jsonc#L9)

## Neighbours

```mermaid
flowchart TB
  job__queue_consumer_orders>"queue consumer orders"]
  data_store__queue_orders[("queue orders")]:::this
  job__queue_consumer_orders --> data_store__queue_orders
  classDef this stroke-width:3px
```
