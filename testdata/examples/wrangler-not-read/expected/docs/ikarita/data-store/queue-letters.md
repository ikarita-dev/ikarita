---
type: Part
title: "queue letters"
description: "Queue: queue name `letters`."
x-ikarita-format: "1"
---

[Map](../README.md) › queue `letters`

# queue `letters`

- Kind: queue
- Code: [`wrangler.toml:34`](../../../wrangler.toml#L34)

## Used for

- [queue consumer `not-read`](../job/queue-consumer-not-read.md): Queue consumer. Takes messages from `letters`.

## What it does

- Queue name: `letters`
- Consumer: `not-read`
- Worker: `not-read`
- Wrangler file: [`wrangler.toml`](../../../wrangler.toml)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [queue consumer `not-read`](../job/queue-consumer-not-read.md) · exact · takes messages from `letters` · [`wrangler.toml:34`](../../../wrangler.toml#L34)

## Neighbours

```mermaid
flowchart TB
  job__queue_consumer_not_read>"queue consumer not-read"]
  data_store__queue_letters[("queue letters")]:::this
  job__queue_consumer_not_read --> data_store__queue_letters
  classDef this stroke-width:3px
```
