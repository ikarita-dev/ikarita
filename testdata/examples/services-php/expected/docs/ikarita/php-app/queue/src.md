---
type: Part
title: "folder queue/src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [PHP program `queue`](../queue.md) › folder `queue/src`

# folder `queue/src`

- Kind: folder
- Code: [`queue/src/Worker.php`](../../../../queue/src/Worker.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [queue service `Amazon SQS`](../../outside-service/service-amazon-sqs.md) · exact · 1 relation of a part inside · [`queue/src/Worker.php:5`](../../../../queue/src/Worker.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app__queue__src["folder src"]:::this
  outside_service__service_amazon_sqs[/"queue service Amazon SQS"/]:::outside
  php_app__queue__src --> outside_service__service_amazon_sqs
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  outside_service__service_amazon_sqs[/"queue service Amazon SQS"/]:::outside
  subgraph php_app__queue__src ["folder src"]
    php_app__queue__src___Pw_Porker_T2ephp["PHP file Worker.php"]
  end
  php_app__queue__src___Pw_Porker_T2ephp --> outside_service__service_amazon_sqs
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `queue/src/Worker.php`](src/+w+orker~2ephp.md) · Takes the orders from the queue. · uses 1, used by 0
