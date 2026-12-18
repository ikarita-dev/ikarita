---
type: Part
title: "queue consumer not-read"
description: "Queue consumer."
x-ikarita-format: "1"
---

[Map](../README.md) › queue consumer `not-read`

# queue consumer `not-read`

- Kind: queue consumer
- Role: job
- Code: [`wrangler.toml:34`](../../../wrangler.toml#L34)

## What it does

- Queue: `letters`
- Worker: `not-read`
- Wrangler file: [`wrangler.toml`](../../../wrangler.toml)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [queue `letters`](../data-store/queue-letters.md) · exact · takes messages from `letters` · [`wrangler.toml:34`](../../../wrangler.toml#L34)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__queue_consumer_not_read>"queue consumer not-read"]:::this
  data_store__queue_letters[("queue letters")]
  job__queue_consumer_not_read --> data_store__queue_letters
  classDef this stroke-width:3px
```
