---
type: Part
title: "Composer package packages/loyalty"
description: "The points that a customer gets for each cake."
x-ikarita-format: "1"
---

[Map](../README.md) › Composer package `packages/loyalty`

# Composer package `packages/loyalty`

- Kind: Composer package
- Output: library
- Code: [`packages/loyalty/composer.json`](../../../packages/loyalty/composer.json)

## What it does

The `description` in `composer.json`: The points that a customer gets for each cake.

Not on the map: 1 configuration file.

## Entry points and pages

- REST `GET /points/{customer}` · [PHP file `packages/loyalty/src/PointsController.php`](packages-loyalty/src/+p+oints+c+ontroller~2ephp.md) · [`packages/loyalty/src/PointsController.php:7`](../../../packages/loyalty/src/PointsController.php#L7)

## Uses

None.

## Used by

- [Laravel app `bakery`](@root.md) · exact · package dependency · [`composer.json:7`](../../../composer.json#L7)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot("Laravel app bakery · website")
  php_app__packages_loyalty("Composer package packages/loyalty · library"):::this
  php_app___Aroot --> php_app__packages_loyalty
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph php_app__packages_loyalty ["Composer package packages/loyalty · library"]
    php_app__packages_loyalty__src["folder src"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `packages/loyalty/src`](packages-loyalty/src.md) · No description yet. · uses 0, used by 0
