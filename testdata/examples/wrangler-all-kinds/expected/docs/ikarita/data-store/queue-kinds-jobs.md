---
type: Part
title: "queue kinds-jobs"
description: "Queue: binding `JOBS`, queue name `kinds-jobs`."
x-ikarita-format: "1"
---

[Map](../README.md) › queue `kinds-jobs`

# queue `kinds-jobs`

- Kind: queue
- Code: [`wrangler.toml:19`](../../../wrangler.toml#L19)

## Used for

- [queue consumer `all-kinds`](../job/queue-consumer-all-kinds.md): Queue consumer. Takes messages from `kinds-jobs`.

## What it does

- Binding: `JOBS`
- Queue name: `kinds-jobs`
- Producer: `all-kinds`
- Consumer: `all-kinds`
- Worker: `all-kinds`
- Wrangler file: [`wrangler.toml`](../../../wrangler.toml)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [queue consumer `all-kinds`](../job/queue-consumer-all-kinds.md) · exact · takes messages from `kinds-jobs` · [`wrangler.toml:23`](../../../wrangler.toml#L23)

## Neighbours

```mermaid
flowchart TB
  job__queue_consumer_all_kinds>"queue consumer all-kinds"]
  data_store__queue_kinds_jobs[("queue kinds-jobs")]:::this
  job__queue_consumer_all_kinds --> data_store__queue_kinds_jobs
  classDef this stroke-width:3px
```
