---
type: Part
title: "Doctrine entities api/src/Entity"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Symfony app `api`](../../api.md) › [folder `api/src`](../src.md) › Doctrine entities `api/src/Entity`

# Doctrine entities `api/src/Entity`

- Kind: Doctrine entities
- Code: [`api/src/Entity/Agent.php`](../../../../../api/src/Entity/Agent.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · 2 relations of parts inside · [`api/src/Entity/Agent.php:5`](../../../../../api/src/Entity/Agent.php#L5)
- [Doctrine repositories `api/src/Repository`](+r+epository.md) · exact · 1 relation of a part inside · [`api/src/Entity/Ticket.php:5`](../../../../../api/src/Entity/Ticket.php#L5)

## Used by

- [Doctrine repositories `api/src/Repository`](+r+epository.md) · exact · 1 relation of a part inside · [`api/src/Repository/TicketRepository.php:5`](../../../../../api/src/Repository/TicketRepository.php#L5)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app__api__src___Pe_Pntity["Doctrine entities Entity"]:::this
  php_app__api__src___Pr_Pepository["Doctrine repositories Repository"]
  php_app__api__src___Pe_Pntity --> data_store__database_postgresql
  php_app__api__src___Pe_Pntity --> php_app__api__src___Pr_Pepository
  php_app__api__src___Pr_Pepository --> php_app__api__src___Pe_Pntity
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 5 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app__api__src___Pr_Pepository["Doctrine repositories Repository"]:::outside
  subgraph php_app__api__src___Pe_Pntity ["Doctrine entities Entity"]
    php_app__api__src___Pe_Pntity___Pa_Pgent_T2ephp["PHP file Agent.php"]
    php_app__api__src___Pe_Pntity___Pt_Picket_T2ephp["PHP file Ticket.php"]
  end
  php_app__api__src___Pe_Pntity___Pa_Pgent_T2ephp --> data_store__database_postgresql
  php_app__api__src___Pe_Pntity___Pt_Picket_T2ephp --> data_store__database_postgresql
  php_app__api__src___Pe_Pntity___Pt_Picket_T2ephp --> php_app__api__src___Pe_Pntity___Pa_Pgent_T2ephp
  php_app__api__src___Pe_Pntity___Pt_Picket_T2ephp --> php_app__api__src___Pr_Pepository
  php_app__api__src___Pr_Pepository --> php_app__api__src___Pe_Pntity___Pt_Picket_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `api/src/Entity/Ticket.php`](+e+ntity/+t+icket~2ephp.md) · One question of a customer, from the first message to the answer. · uses 3, used by 1

### Row 2

- [PHP file `api/src/Entity/Agent.php`](+e+ntity/+a+gent~2ephp.md) · A person who answers tickets. · uses 1, used by 1
