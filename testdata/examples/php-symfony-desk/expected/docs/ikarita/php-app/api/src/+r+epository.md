---
type: Part
title: "Doctrine repositories api/src/Repository"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Symfony app `api`](../../api.md) › [folder `api/src`](../src.md) › Doctrine repositories `api/src/Repository`

# Doctrine repositories `api/src/Repository`

- Kind: Doctrine repositories
- Code: [`api/src/Repository/TicketRepository.php`](../../../../../api/src/Repository/TicketRepository.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`api/src/Repository/TicketRepository.php:6`](../../../../../api/src/Repository/TicketRepository.php#L6)
- [Doctrine entities `api/src/Entity`](+e+ntity.md) · exact · 1 relation of a part inside · [`api/src/Repository/TicketRepository.php:5`](../../../../../api/src/Repository/TicketRepository.php#L5)

## Used by

- [Symfony controllers `api/src/Controller`](+c+ontroller.md) · exact · 1 relation of a part inside · [`api/src/Controller/TicketController.php:6`](../../../../../api/src/Controller/TicketController.php#L6)
- [Doctrine entities `api/src/Entity`](+e+ntity.md) · exact · 1 relation of a part inside · [`api/src/Entity/Ticket.php:5`](../../../../../api/src/Entity/Ticket.php#L5)
- [message handlers `api/src/MessageHandler`](+m+essage+h+andler.md) · exact · 1 relation of a part inside · [`api/src/MessageHandler/CloseTicketHandler.php:6`](../../../../../api/src/MessageHandler/CloseTicketHandler.php#L6)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app__api__src___Pc_Pontroller["Symfony controllers Controller"]
  php_app__api__src___Pe_Pntity["Doctrine entities Entity"]
  php_app__api__src___Pm_Pessage_Ph_Pandler["message handlers MessageHandler"]
  php_app__api__src___Pr_Pepository["Doctrine repositories Repository"]:::this
  php_app__api__src___Pc_Pontroller --> php_app__api__src___Pr_Pepository
  php_app__api__src___Pe_Pntity --> php_app__api__src___Pr_Pepository
  php_app__api__src___Pm_Pessage_Ph_Pandler --> php_app__api__src___Pr_Pepository
  php_app__api__src___Pr_Pepository --> data_store__database_postgresql
  php_app__api__src___Pr_Pepository --> php_app__api__src___Pe_Pntity
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 4 related parts outside and 5 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app__api__src___Pc_Pontroller["Symfony controllers Controller"]:::outside
  php_app__api__src___Pe_Pntity["Doctrine entities Entity"]:::outside
  php_app__api__src___Pm_Pessage_Ph_Pandler["message handlers MessageHandler"]:::outside
  subgraph php_app__api__src___Pr_Pepository ["Doctrine repositories Repository"]
    php_app__api__src___Pr_Pepository___Pt_Picket_Pr_Pepository_T2ephp["PHP file TicketRepository.php"]
  end
  php_app__api__src___Pr_Pepository___Pt_Picket_Pr_Pepository_T2ephp --> data_store__database_postgresql
  php_app__api__src___Pr_Pepository___Pt_Picket_Pr_Pepository_T2ephp --> php_app__api__src___Pe_Pntity
  php_app__api__src___Pc_Pontroller --> php_app__api__src___Pr_Pepository___Pt_Picket_Pr_Pepository_T2ephp
  php_app__api__src___Pe_Pntity --> php_app__api__src___Pr_Pepository___Pt_Picket_Pr_Pepository_T2ephp
  php_app__api__src___Pm_Pessage_Ph_Pandler --> php_app__api__src___Pr_Pepository___Pt_Picket_Pr_Pepository_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `api/src/Repository/TicketRepository.php`](+r+epository/+t+icket+r+epository~2ephp.md) · No description yet. · uses 2, used by 3
