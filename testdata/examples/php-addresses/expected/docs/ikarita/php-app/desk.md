---
type: Part
title: "Symfony app desk"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Symfony app `desk`

# Symfony app `desk`

- Kind: Symfony app
- Output: website
- Code: [`desk/composer.json`](../../../desk/composer.json)
- Tags: `symfony/framework-bundle`

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [code hosting service `GitHub`](../outside-service/service-github.md) · approximate · address `api.github.com` · [`desk/config/packages/framework.yaml:5`](../../../desk/config/packages/framework.yaml#L5)
- [payment service `Stripe`](../outside-service/service-stripe.md) · approximate · 1 relation of a part inside · [`desk/src/Pay.php:16`](../../../desk/src/Pay.php#L16)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app__desk("Symfony app desk · website"):::this
  outside_service__service_github[/"code hosting service GitHub"/]
  outside_service__service_stripe[/"payment service Stripe"/]
  php_app__desk -.-> outside_service__service_github
  php_app__desk -.-> outside_service__service_stripe
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph php_app__desk ["Symfony app desk · website"]
    php_app__desk__src["folder src"]
  end
  php_app__desk__src -.-> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `desk/src`](desk/src.md) · No description yet. · uses 1, used by 0
