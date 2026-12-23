---
type: Part
title: "PHP program queue"
description: "A program that uses only the queue of AWS."
x-ikarita-format: "1"
---

[Map](../README.md) › PHP program `queue`

# PHP program `queue`

- Kind: PHP program
- Code: [`queue/composer.json`](../../../queue/composer.json)

## What it does

The `description` in `composer.json`: A program that uses only the queue of AWS.

## Entry points and pages

None.

## Uses

- [queue service `Amazon SQS`](../outside-service/service-amazon-sqs.md) · exact · package `aws/aws-sdk-php`, and 1 relation of a part inside · [`queue/composer.json:6`](../../../queue/composer.json#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app__queue("PHP program queue"):::this
  outside_service__service_amazon_sqs[/"queue service Amazon SQS"/]
  php_app__queue --> outside_service__service_amazon_sqs
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  outside_service__service_amazon_sqs[/"queue service Amazon SQS"/]:::outside
  subgraph php_app__queue ["PHP program queue"]
    php_app__queue__src["folder src"]
  end
  php_app__queue__src --> outside_service__service_amazon_sqs
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `queue/src`](queue/src.md) · No description yet. · uses 1, used by 0
