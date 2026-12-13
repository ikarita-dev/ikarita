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

## Uses

None at this level.

## Used by

- [crate `worker-a`](../crate/worker-a.md) · exact · binding `EVENTS` · [`workers/a/src/lib.rs:9`](../../../workers/a/src/lib.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__worker_a("crate worker-a · Worker")
  data_store__queue_events[("queue events")]:::this
  crate__worker_a --> data_store__queue_events
  classDef this stroke-width:3px
```
