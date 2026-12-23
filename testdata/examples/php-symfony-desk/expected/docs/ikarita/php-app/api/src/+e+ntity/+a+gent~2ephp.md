---
type: Part
title: "PHP file api/src/Entity/Agent.php"
description: "A person who answers tickets."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Symfony app `api`](../../../api.md) › [folder `api/src`](../../src.md) › [Doctrine entities `api/src/Entity`](../+e+ntity.md) › PHP file `api/src/Entity/Agent.php`

# PHP file `api/src/Entity/Agent.php`

- Kind: PHP file
- Code: [`api/src/Entity/Agent.php`](../../../../../../api/src/Entity/Agent.php)

## What it does

> A person who answers tickets.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../../data-store/database-postgresql.md) · exact · package `doctrine/orm` · [`api/src/Entity/Agent.php:5`](../../../../../../api/src/Entity/Agent.php#L5)

## Used by

- [PHP file `api/src/Entity/Ticket.php`](+t+icket~2ephp.md) · exact · class `App\Entity\Agent` · [`api/src/Entity/Ticket.php:14`](../../../../../../api/src/Entity/Ticket.php#L14)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app__api__src___Pe_Pntity___Pa_Pgent_T2ephp["PHP file Agent.php"]:::this
  php_app__api__src___Pe_Pntity___Pt_Picket_T2ephp["PHP file Ticket.php"]
  php_app__api__src___Pe_Pntity___Pa_Pgent_T2ephp --> data_store__database_postgresql
  php_app__api__src___Pe_Pntity___Pt_Picket_T2ephp --> php_app__api__src___Pe_Pntity___Pa_Pgent_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
