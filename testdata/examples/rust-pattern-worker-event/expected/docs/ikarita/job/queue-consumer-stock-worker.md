---
type: Part
title: "queue consumer stock-worker"
description: "Queue consumer."
x-ikarita-format: "1"
---

[Map](../README.md) › queue consumer `stock-worker`

# queue consumer `stock-worker`

- Kind: queue consumer
- Role: job
- Code: [`wrangler.toml:10`](../../../wrangler.toml#L10)

## What it does

- Queue: `stock-updates`
- Worker: `stock-worker`
- Wrangler file: [`wrangler.toml`](../../../wrangler.toml)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [crate `stock-worker`](../crate/stock-worker.md) · exact · runs `queue` · [`wrangler.toml:10`](../../../wrangler.toml#L10)
- [queue `stock-updates`](../data-store/queue-stock-updates.md) · exact · takes messages from `stock-updates` · [`wrangler.toml:10`](../../../wrangler.toml#L10)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__stock_worker("crate stock-worker · Worker")
  job__queue_consumer_stock_worker>"queue consumer stock-worker"]:::this
  data_store__queue_stock_updates[("queue stock-updates")]
  job__queue_consumer_stock_worker --> crate__stock_worker
  job__queue_consumer_stock_worker --> data_store__queue_stock_updates
  classDef this stroke-width:3px
```
