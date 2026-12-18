---
type: Part
title: "folder workers/orders/src"
description: "The Worker of the orders: it takes each order and handles the queue."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Worker `workers/orders`](../workers-orders.md) › folder `workers/orders/src`

# folder `workers/orders/src`

- Kind: folder
- Code: [`workers/orders/src/index.ts`](../../../../workers/orders/src/index.ts)

## What it does

> The Worker of the orders: it takes each order and handles the queue.

## Entry points and pages

- Worker `fetch` · [TypeScript file `workers/orders/src/index.ts`](src/index~2ets.md) · [`workers/orders/src/index.ts:8`](../../../../workers/orders/src/index.ts#L8)
- Worker `queue` · [TypeScript file `workers/orders/src/index.ts`](src/index~2ets.md) · [`workers/orders/src/index.ts:13`](../../../../workers/orders/src/index.ts#L13)

## Uses

None.

## Used by

- [queue consumer `orders`](../../job/queue-consumer-orders.md) · exact · 1 relation of a part inside · [`workers/orders/wrangler.jsonc:9`](../../../../workers/orders/wrangler.jsonc#L9)

## Neighbours

```mermaid
flowchart TB
  js_app__workers_orders__src["folder src"]:::this
  job__queue_consumer_orders>"queue consumer orders"]:::outside
  job__queue_consumer_orders --> js_app__workers_orders__src
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  job__queue_consumer_orders>"queue consumer orders"]:::outside
  subgraph js_app__workers_orders__src ["folder src"]
    js_app__workers_orders__src__format_T2ets["TypeScript file format.ts"]
    js_app__workers_orders__src__index_T2ets["TypeScript file index.ts"]
  end
  job__queue_consumer_orders --> js_app__workers_orders__src__index_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `workers/orders/src/format.ts`](src/format~2ets.md) · No description in the code. · uses 0, used by 0
- [TypeScript file `workers/orders/src/index.ts`](src/index~2ets.md) · The Worker of the orders: it takes each order and handles the queue. · uses 0, used by 1
