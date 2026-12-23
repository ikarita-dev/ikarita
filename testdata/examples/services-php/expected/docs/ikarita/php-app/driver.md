---
type: Part
title: "Symfony app driver"
description: "A Symfony app with a driver in doctrine.yaml, and Redis."
x-ikarita-format: "1"
---

[Map](../README.md) › Symfony app `driver`

# Symfony app `driver`

- Kind: Symfony app
- Output: website
- Code: [`driver/composer.json`](../../../driver/composer.json)
- Tags: `doctrine/orm`, `symfony/framework-bundle`

## What it does

The `description` in `composer.json`: A Symfony app with a driver in doctrine.yaml, and Redis.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../data-store/database-mysql.md) · exact · package `doctrine/orm`, and 1 relation of a part inside · [`driver/composer.json:7`](../../../driver/composer.json#L7)
- [Redis database `Redis`](../data-store/database-redis.md) · exact · package `ext-redis`, and 1 relation of a part inside · [`driver/composer.json:6`](../../../driver/composer.json#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]
  data_store__database_redis[("Redis database Redis")]
  php_app__driver("Symfony app driver · website"):::this
  php_app__driver --> data_store__database_mysql
  php_app__driver --> data_store__database_redis
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  data_store__database_redis[("Redis database Redis")]:::outside
  subgraph php_app__driver ["Symfony app driver · website"]
    php_app__driver__src["folder src"]
  end
  php_app__driver__src --> data_store__database_mysql
  php_app__driver__src --> data_store__database_redis
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `driver/src`](driver/src.md) · No description yet. · uses 2, used by 0
