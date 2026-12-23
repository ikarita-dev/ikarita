---
type: Part
title: "folder driver/src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Symfony app `driver`](../driver.md) › folder `driver/src`

# folder `driver/src`

- Kind: folder
- Code: [`driver/src/Cache.php`](../../../../driver/src/Cache.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../data-store/database-mysql.md) · exact · 1 relation of a part inside · [`driver/src/Entity/Ship.php:5`](../../../../driver/src/Entity/Ship.php#L5)
- [Redis database `Redis`](../../data-store/database-redis.md) · exact · 1 relation of a part inside · [`driver/src/Cache.php:8`](../../../../driver/src/Cache.php#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  data_store__database_redis[("Redis database Redis")]:::outside
  php_app__driver__src["folder src"]:::this
  php_app__driver__src --> data_store__database_mysql
  php_app__driver__src --> data_store__database_redis
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  data_store__database_redis[("Redis database Redis")]:::outside
  subgraph php_app__driver__src ["folder src"]
    php_app__driver__src___Pc_Pache_T2ephp["PHP file Cache.php"]
    php_app__driver__src___Pe_Pntity["Doctrine entities Entity"]
  end
  php_app__driver__src___Pc_Pache_T2ephp --> data_store__database_redis
  php_app__driver__src___Pe_Pntity --> data_store__database_mysql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `driver/src/Cache.php`](src/+c+ache~2ephp.md) · Keeps the positions of the ships for one minute. · uses 1, used by 0
- [Doctrine entities `driver/src/Entity`](src/+e+ntity.md) · No description yet. · uses 1, used by 0
