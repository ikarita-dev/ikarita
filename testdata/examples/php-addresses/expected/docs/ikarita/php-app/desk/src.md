---
type: Part
title: "folder desk/src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Symfony app `desk`](../desk.md) › folder `desk/src`

# folder `desk/src`

- Kind: folder
- Code: [`desk/src/Pay.php`](../../../../desk/src/Pay.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [payment service `Stripe`](../../outside-service/service-stripe.md) · approximate · 1 relation of a part inside · [`desk/src/Pay.php:16`](../../../../desk/src/Pay.php#L16)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app__desk__src["folder src"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  php_app__desk__src -.-> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph php_app__desk__src ["folder src"]
    php_app__desk__src___Pp_Pay_T2ephp["PHP file Pay.php"]
  end
  php_app__desk__src___Pp_Pay_T2ephp -.-> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `desk/src/Pay.php`](src/+p+ay~2ephp.md) · Asks the bank if a trip is paid. · uses 1, used by 0
