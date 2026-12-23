---
type: Part
title: "PHP file queue/src/Worker.php"
description: "Takes the orders from the queue."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [PHP program `queue`](../../queue.md) › [folder `queue/src`](../src.md) › PHP file `queue/src/Worker.php`

# PHP file `queue/src/Worker.php`

- Kind: PHP file
- Code: [`queue/src/Worker.php`](../../../../../queue/src/Worker.php)

## What it does

> Takes the orders from the queue.

## Entry points and pages

None.

## Uses

- [queue service `Amazon SQS`](../../../outside-service/service-amazon-sqs.md) · exact · package `aws/aws-sdk-php` · [`queue/src/Worker.php:5`](../../../../../queue/src/Worker.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app__queue__src___Pw_Porker_T2ephp["PHP file Worker.php"]:::this
  outside_service__service_amazon_sqs[/"queue service Amazon SQS"/]:::outside
  php_app__queue__src___Pw_Porker_T2ephp --> outside_service__service_amazon_sqs
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
