---
type: Part
title: "queue service Amazon SQS"
description: "Queue service."
x-ikarita-format: "1"
---

[Map](../README.md) › queue service `Amazon SQS`

# queue service `Amazon SQS`

- Kind: queue service
- Role: outside service
- Code: [`queue/composer.json:6`](../../../queue/composer.json#L6)

## Used for

`queue › src ›`

- [PHP file `queue/src/Worker.php`](../php-app/queue/src/+w+orker~2ephp.md): Takes the orders from the queue. Package `aws/aws-sdk-php`.

## What it does

- Package: `aws/aws-sdk-php ^3.300 in queue/composer.json`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [PHP program `queue`](../php-app/queue.md) · exact · package `aws/aws-sdk-php`, and 1 relation of a part inside · [`queue/composer.json:6`](../../../queue/composer.json#L6)

## Neighbours

```mermaid
flowchart TB
  php_app__queue("PHP program queue")
  outside_service__service_amazon_sqs[/"queue service Amazon SQS"/]:::this
  php_app__queue --> outside_service__service_amazon_sqs
  classDef this stroke-width:3px
```
