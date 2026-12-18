---
type: Part
title: "queue consumer b"
description: "Queue consumer."
x-ikarita-format: "1"
---

[Map](../README.md) › queue consumer `b`

# queue consumer `b`

- Kind: queue consumer
- Role: job
- Code: [`workers/b/wrangler.toml:11`](../../../workers/b/wrangler.toml#L11)

## What it does

- Queue: `events-staging`
- Worker: `b`
- Wrangler file: [`workers/b/wrangler.toml`](../../../workers/b/wrangler.toml)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [queue `events`](../data-store/queue-events.md) · exact · takes messages from `events-staging` · [`workers/b/wrangler.toml:11`](../../../workers/b/wrangler.toml#L11)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__queue_consumer_b>"queue consumer b"]:::this
  data_store__queue_events[("queue events")]
  job__queue_consumer_b --> data_store__queue_events
  classDef this stroke-width:3px
```
