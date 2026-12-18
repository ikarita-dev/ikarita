---
type: Part
title: "queue stock-updates"
description: "Queue: queue name `stock-updates`."
x-ikarita-format: "1"
---

[Map](../README.md) › queue `stock-updates`

# queue `stock-updates`

- Kind: queue
- Code: [`wrangler.toml:10`](../../../wrangler.toml#L10)

## Used for

- [queue consumer `stock-worker`](../job/queue-consumer-stock-worker.md): Queue consumer. Takes messages from `stock-updates`.

## What it does

- Queue name: `stock-updates`
- Consumer: `stock-worker`
- Worker: `stock-worker`
- Wrangler file: [`wrangler.toml`](../../../wrangler.toml)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [queue consumer `stock-worker`](../job/queue-consumer-stock-worker.md) · exact · takes messages from `stock-updates` · [`wrangler.toml:10`](../../../wrangler.toml#L10)

## Neighbours

```mermaid
flowchart TB
  job__queue_consumer_stock_worker>"queue consumer stock-worker"]
  data_store__queue_stock_updates[("queue stock-updates")]:::this
  job__queue_consumer_stock_worker --> data_store__queue_stock_updates
  classDef this stroke-width:3px
```
