---
type: Part
title: "queue events"
description: "Queue: binding `EVENTS`, queue name `events`."
x-ikarita-format: "1"
---

[Map](../README.md) › queue `events`

# queue `events`

- Kind: queue
- Code: [`workers/a/wrangler.toml:10`](../../../workers/a/wrangler.toml#L10)

## Used for

- [queue consumer `b`](../job/queue-consumer-b.md): Queue consumer. Takes messages from `events-staging`.
- [crate `worker-a`](../crate/worker-a.md): The Worker A: it writes the events of each request into its database. Binding `EVENTS`.

## What it does

- Binding: `EVENTS`
- Queue name: `events`
- Environment: `staging: events-staging`
- Producer: `a`
- Consumer: `b`
- Worker: `a`
- Worker: `b`
- Wrangler file: [`workers/a/wrangler.toml`](../../../workers/a/wrangler.toml)
- Wrangler file: [`workers/b/wrangler.toml`](../../../workers/b/wrangler.toml)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `worker-a`](../crate/worker-a.md) · exact · binding `EVENTS` · [`workers/a/src/lib.rs:9`](../../../workers/a/src/lib.rs#L9)
- [queue consumer `b`](../job/queue-consumer-b.md) · exact · takes messages from `events-staging` · [`workers/b/wrangler.toml:11`](../../../workers/b/wrangler.toml#L11)

## Neighbours

```mermaid
flowchart TB
  crate__worker_a("crate worker-a · Worker")
  job__queue_consumer_b>"queue consumer b"]
  data_store__queue_events[("queue events")]:::this
  crate__worker_a --> data_store__queue_events
  job__queue_consumer_b --> data_store__queue_events
  classDef this stroke-width:3px
```
