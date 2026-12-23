---
type: Part
title: "PHP file api/src/Entity/Ticket.php"
description: "One question of a customer, from the first message to the answer."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Symfony app `api`](../../../api.md) › [folder `api/src`](../../src.md) › [Doctrine entities `api/src/Entity`](../+e+ntity.md) › PHP file `api/src/Entity/Ticket.php`

# PHP file `api/src/Entity/Ticket.php`

- Kind: PHP file
- Code: [`api/src/Entity/Ticket.php`](../../../../../../api/src/Entity/Ticket.php)

## What it does

> One question of a customer, from the first message to the answer.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../../data-store/database-postgresql.md) · exact · package `doctrine/orm` · [`api/src/Entity/Ticket.php:6`](../../../../../../api/src/Entity/Ticket.php#L6)
- [PHP file `api/src/Entity/Agent.php`](+a+gent~2ephp.md) · exact · class `App\Entity\Agent` · [`api/src/Entity/Ticket.php:14`](../../../../../../api/src/Entity/Ticket.php#L14)
- [Doctrine repositories `api/src/Repository`](../+r+epository.md) · exact · 1 relation of a part inside · [`api/src/Entity/Ticket.php:5`](../../../../../../api/src/Entity/Ticket.php#L5)

## Used by

- [Doctrine repositories `api/src/Repository`](../+r+epository.md) · exact · 1 relation of a part inside · [`api/src/Repository/TicketRepository.php:5`](../../../../../../api/src/Repository/TicketRepository.php#L5)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app__api__src___Pe_Pntity___Pa_Pgent_T2ephp["PHP file Agent.php"]
  php_app__api__src___Pe_Pntity___Pt_Picket_T2ephp["PHP file Ticket.php"]:::this
  php_app__api__src___Pr_Pepository["Doctrine repositories Repository"]:::outside
  php_app__api__src___Pe_Pntity___Pt_Picket_T2ephp --> data_store__database_postgresql
  php_app__api__src___Pe_Pntity___Pt_Picket_T2ephp --> php_app__api__src___Pe_Pntity___Pa_Pgent_T2ephp
  php_app__api__src___Pe_Pntity___Pt_Picket_T2ephp --> php_app__api__src___Pr_Pepository
  php_app__api__src___Pr_Pepository --> php_app__api__src___Pe_Pntity___Pt_Picket_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
