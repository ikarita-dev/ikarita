---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- Analytics Engine datasets
  - [`wrangler.toml:11`](../../wrangler.toml#L11)
  - [`wrangler.toml:45`](../../wrangler.toml#L45)
- Browser Rendering bindings
  - [`wrangler.toml:12`](../../wrangler.toml#L12)
  - [`wrangler.toml:46`](../../wrangler.toml#L46)
- Hyperdrive configurations
  - [`wrangler.toml:8`](../../wrangler.toml#L8)
  - [`wrangler.toml:42`](../../wrangler.toml#L42)
- SQL tables
- UTCP entry points
- Vectorize indexes
  - [`wrangler.toml:9`](../../wrangler.toml#L9)
  - [`wrangler.toml:43`](../../wrangler.toml#L43)
- Workers AI bindings
  - [`wrangler.toml:10`](../../wrangler.toml#L10)
  - [`wrangler.toml:44`](../../wrangler.toml#L44)
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- dead-letter queues
  - [`wrangler.toml:35`](../../wrangler.toml#L35)
- entry points of frameworks with no pattern
- jobs whose code is not on the map
  - [`wrangler.toml:5`](../../wrangler.toml#L5)
  - [`wrangler.toml:34`](../../wrangler.toml#L34)
- migrations of Durable Objects
  - [`wrangler.toml:16`](../../wrangler.toml#L16)
  - [`wrangler.toml:50`](../../wrangler.toml#L50)
- other Wrangler bindings
  - [`wrangler.toml:17`](../../wrangler.toml#L17)
  - [`wrangler.toml:18`](../../wrangler.toml#L18)
  - [`wrangler.toml:19`](../../wrangler.toml#L19)
  - [`wrangler.toml:20`](../../wrangler.toml#L20)
  - [`wrangler.toml:21`](../../wrangler.toml#L21)
  - [`wrangler.toml:22`](../../wrangler.toml#L22)
  - [`wrangler.toml:23`](../../wrangler.toml#L23)
  - [`wrangler.toml:24`](../../wrangler.toml#L24)
  - [`wrangler.toml:25`](../../wrangler.toml#L25)
  - [`wrangler.toml:27`](../../wrangler.toml#L27)
  - [`wrangler.toml:28`](../../wrangler.toml#L28)
  - [`wrangler.toml:29`](../../wrangler.toml#L29)
  - [`wrangler.toml:30`](../../wrangler.toml#L30)
  - [`wrangler.toml:31`](../../wrangler.toml#L31)
  - [`wrangler.toml:51`](../../wrangler.toml#L51)
  - [`wrangler.toml:52`](../../wrangler.toml#L52)
  - [`wrangler.toml:53`](../../wrangler.toml#L53)
  - [`wrangler.toml:54`](../../wrangler.toml#L54)
  - [`wrangler.toml:55`](../../wrangler.toml#L55)
  - [`wrangler.toml:56`](../../wrangler.toml#L56)
  - [`wrangler.toml:57`](../../wrangler.toml#L57)
  - [`wrangler.toml:58`](../../wrangler.toml#L58)
  - [`wrangler.toml:59`](../../wrangler.toml#L59)
  - [`wrangler.toml:61`](../../wrangler.toml#L61)
  - [`wrangler.toml:62`](../../wrangler.toml#L62)
  - [`wrangler.toml:63`](../../wrangler.toml#L63)
  - [`wrangler.toml:64`](../../wrangler.toml#L64)
  - [`wrangler.toml:65`](../../wrangler.toml#L65)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- service bindings between Workers
  - [`wrangler.toml:4`](../../wrangler.toml#L4)
  - [`wrangler.toml:38`](../../wrangler.toml#L38)
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux
- variables and secrets of a Worker
  - [`wrangler.toml:13`](../../wrangler.toml#L13)
  - [`wrangler.toml:14`](../../wrangler.toml#L14)
  - [`wrangler.toml:15`](../../wrangler.toml#L15)
  - [`wrangler.toml:47`](../../wrangler.toml#L47)
  - [`wrangler.toml:48`](../../wrangler.toml#L48)
  - [`wrangler.toml:49`](../../wrangler.toml#L49)

## Descriptions

0 of 0 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

## The top of the repository

The top of the repository has 3 parts and 1 relation.

```mermaid
flowchart TB
  job__cron_trigger_not_read>"cron trigger not-read"]
  job__queue_consumer_not_read>"queue consumer not-read"]
  data_store__queue_letters[("queue letters")]
  job__queue_consumer_not_read --> data_store__queue_letters
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows. The jobs are in the first rows.

### Row 1

- [cron trigger `not-read`](job/cron-trigger-not-read.md) · Cron trigger. · uses 0, used by 0
- [queue consumer `not-read`](job/queue-consumer-not-read.md) · Queue consumer. · uses 1, used by 0

### Row 2

- [queue `letters`](data-store/queue-letters.md) · Queue: queue name `letters`. · uses 0, used by 1
