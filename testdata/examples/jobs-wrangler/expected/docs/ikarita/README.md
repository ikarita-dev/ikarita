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

- Rust code inside macro calls
- Rust relations through a re-export, a glob import or a method call
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls through a trait
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- static folders of Rust code in a library other than tower-http, Actix, Rocket, Warp, rust-embed and include_dir
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux
- which Rust code a cfg condition or a feature turns off
- worker::Router routes that are not in one chain from Router::new

## Descriptions

1 of 5 parts has no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [TypeScript file `workers/orders/src/format.ts`](js-app/workers-orders/src/format~2ets.md) · [`workers/orders/src/format.ts`](../../workers/orders/src/format.ts)

## The top of the repository

The top of the repository has 5 parts and 3 relations.

```mermaid
flowchart TB
  crate__nightly("crate nightly · Worker")
  job__cron_trigger_nightly>"cron trigger nightly"]
  js_app__workers_orders("Worker workers/orders")
  job__queue_consumer_orders>"queue consumer orders"]
  data_store__queue_orders[("queue orders")]
  job__cron_trigger_nightly --> crate__nightly
  job__queue_consumer_orders --> js_app__workers_orders
  job__queue_consumer_orders --> data_store__queue_orders
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows. The jobs are in the first rows.

### Row 1

- [cron trigger `nightly`](job/cron-trigger-nightly.md) · Cron trigger. · uses 1, used by 0
- [queue consumer `orders`](job/queue-consumer-orders.md) · Queue consumer. · uses 2, used by 0

### Row 2

- [crate `nightly`](crate/nightly.md) · Worker · The Worker that cleans the old orders each night. · uses 0, used by 1
- [Worker `workers/orders`](js-app/workers-orders.md) · The Worker that takes the orders and sends them to the queue. · uses 0, used by 1

### Row 3

- [queue `orders`](data-store/queue-orders.md) · Queue: binding `ORDERS`, queue name `orders`. · uses 0, used by 1
