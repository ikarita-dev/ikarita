---
type: Part
title: "Redis database Redis"
description: "Redis database."
x-ikarita-format: "1"
---

[Map](../README.md) › Redis database `Redis`

# Redis database `Redis`

- Kind: Redis database
- Code: [`driver/composer.json:6`](../../../driver/composer.json#L6)

## Used for

`driver › src ›`

- [PHP file `driver/src/Cache.php`](../php-app/driver/src/+c+ache~2ephp.md): Keeps the positions of the ships for one minute. Package `ext-redis`.

## What it does

- Package: `ext-redis * in driver/composer.json`
- Variable that these files read: `REDIS_URL`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Symfony app `driver`](../php-app/driver.md) · exact · package `ext-redis`, and 1 relation of a part inside · [`driver/composer.json:6`](../../../driver/composer.json#L6)

## Neighbours

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::this
  php_app__driver("Symfony app driver · website")
  php_app__driver --> data_store__database_redis
  classDef this stroke-width:3px
```
