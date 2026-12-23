---
type: Part
title: "PHP file driver/src/Cache.php"
description: "Keeps the positions of the ships for one minute."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Symfony app `driver`](../../driver.md) › [folder `driver/src`](../src.md) › PHP file `driver/src/Cache.php`

# PHP file `driver/src/Cache.php`

- Kind: PHP file
- Code: [`driver/src/Cache.php`](../../../../../driver/src/Cache.php)

## What it does

> Keeps the positions of the ships for one minute.

## Entry points and pages

None.

## Uses

- [Redis database `Redis`](../../../data-store/database-redis.md) · exact · package `ext-redis` · [`driver/src/Cache.php:8`](../../../../../driver/src/Cache.php#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::outside
  php_app__driver__src___Pc_Pache_T2ephp["PHP file Cache.php"]:::this
  php_app__driver__src___Pc_Pache_T2ephp --> data_store__database_redis
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
