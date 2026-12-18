---
type: Part
title: "queue consumer all-kinds"
description: "Queue consumer."
x-ikarita-format: "1"
---

[Map](../README.md) › queue consumer `all-kinds`

# queue consumer `all-kinds`

- Kind: queue consumer
- Role: job
- Code: [`wrangler.toml:23`](../../../wrangler.toml#L23)

## What it does

- Queue: `kinds-jobs`
- Worker: `all-kinds`
- Wrangler file: [`wrangler.toml`](../../../wrangler.toml)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [queue `kinds-jobs`](../data-store/queue-kinds-jobs.md) · exact · takes messages from `kinds-jobs` · [`wrangler.toml:23`](../../../wrangler.toml#L23)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__queue_consumer_all_kinds>"queue consumer all-kinds"]:::this
  data_store__queue_kinds_jobs[("queue kinds-jobs")]
  job__queue_consumer_all_kinds --> data_store__queue_kinds_jobs
  classDef this stroke-width:3px
```
