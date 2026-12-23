---
type: Part
title: "PHP file api/src/Repository/TicketRepository.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Symfony app `api`](../../../api.md) › [folder `api/src`](../../src.md) › [Doctrine repositories `api/src/Repository`](../+r+epository.md) › PHP file `api/src/Repository/TicketRepository.php`

# PHP file `api/src/Repository/TicketRepository.php`

- Kind: PHP file
- Code: [`api/src/Repository/TicketRepository.php`](../../../../../../api/src/Repository/TicketRepository.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../../data-store/database-postgresql.md) · exact · package `doctrine/orm` · [`api/src/Repository/TicketRepository.php:6`](../../../../../../api/src/Repository/TicketRepository.php#L6)
- [Doctrine entities `api/src/Entity`](../+e+ntity.md) · exact · 1 relation of a part inside · [`api/src/Repository/TicketRepository.php:5`](../../../../../../api/src/Repository/TicketRepository.php#L5)

## Used by

- [Symfony controllers `api/src/Controller`](../+c+ontroller.md) · exact · 1 relation of a part inside · [`api/src/Controller/TicketController.php:6`](../../../../../../api/src/Controller/TicketController.php#L6)
- [Doctrine entities `api/src/Entity`](../+e+ntity.md) · exact · 1 relation of a part inside · [`api/src/Entity/Ticket.php:5`](../../../../../../api/src/Entity/Ticket.php#L5)
- [message handlers `api/src/MessageHandler`](../+m+essage+h+andler.md) · exact · 1 relation of a part inside · [`api/src/MessageHandler/CloseTicketHandler.php:6`](../../../../../../api/src/MessageHandler/CloseTicketHandler.php#L6)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app__api__src___Pr_Pepository___Pt_Picket_Pr_Pepository_T2ephp["PHP file TicketRepository.php"]:::this
  php_app__api__src___Pc_Pontroller["Symfony controllers Controller"]:::outside
  php_app__api__src___Pe_Pntity["Doctrine entities Entity"]:::outside
  php_app__api__src___Pm_Pessage_Ph_Pandler["message handlers MessageHandler"]:::outside
  php_app__api__src___Pr_Pepository___Pt_Picket_Pr_Pepository_T2ephp --> data_store__database_postgresql
  php_app__api__src___Pr_Pepository___Pt_Picket_Pr_Pepository_T2ephp --> php_app__api__src___Pe_Pntity
  php_app__api__src___Pc_Pontroller --> php_app__api__src___Pr_Pepository___Pt_Picket_Pr_Pepository_T2ephp
  php_app__api__src___Pe_Pntity --> php_app__api__src___Pr_Pepository___Pt_Picket_Pr_Pepository_T2ephp
  php_app__api__src___Pm_Pessage_Ph_Pandler --> php_app__api__src___Pr_Pepository___Pt_Picket_Pr_Pepository_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
