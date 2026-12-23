---
type: Part
title: "Doctrine entities driver/src/Entity"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Symfony app `driver`](../../driver.md) › [folder `driver/src`](../src.md) › Doctrine entities `driver/src/Entity`

# Doctrine entities `driver/src/Entity`

- Kind: Doctrine entities
- Code: [`driver/src/Entity/Ship.php`](../../../../../driver/src/Entity/Ship.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../data-store/database-mysql.md) · exact · 1 relation of a part inside · [`driver/src/Entity/Ship.php:5`](../../../../../driver/src/Entity/Ship.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app__driver__src___Pe_Pntity["Doctrine entities Entity"]:::this
  php_app__driver__src___Pe_Pntity --> data_store__database_mysql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  subgraph php_app__driver__src___Pe_Pntity ["Doctrine entities Entity"]
    php_app__driver__src___Pe_Pntity___Ps_Phip_T2ephp["PHP file Ship.php"]
  end
  php_app__driver__src___Pe_Pntity___Ps_Phip_T2ephp --> data_store__database_mysql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `driver/src/Entity/Ship.php`](+e+ntity/+s+hip~2ephp.md) · No description yet. · uses 1, used by 0
