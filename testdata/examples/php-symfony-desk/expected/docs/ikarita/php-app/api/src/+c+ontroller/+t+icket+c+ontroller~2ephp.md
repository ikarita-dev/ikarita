---
type: Part
title: "PHP file api/src/Controller/TicketController.php"
description: "Shows the tickets to the agents."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Symfony app `api`](../../../api.md) › [folder `api/src`](../../src.md) › [Symfony controllers `api/src/Controller`](../+c+ontroller.md) › PHP file `api/src/Controller/TicketController.php`

# PHP file `api/src/Controller/TicketController.php`

- Kind: PHP file
- Code: [`api/src/Controller/TicketController.php`](../../../../../../api/src/Controller/TicketController.php)

## What it does

> Shows the tickets to the agents.

## Entry points and pages

- REST `POST /tickets/{id}/close` · [`api/src/Controller/TicketController.php:22`](../../../../../../api/src/Controller/TicketController.php#L22)
- Page `ticket/show.html.twig` · [`api/templates/ticket/show.html.twig`](../../../../../../api/templates/ticket/show.html.twig)

## Uses

- [Messenger messages `api/src/Message`](../+m+essage.md) · exact · 1 relation of a part inside · [`api/src/Controller/TicketController.php:5`](../../../../../../api/src/Controller/TicketController.php#L5)
- [Doctrine repositories `api/src/Repository`](../+r+epository.md) · exact · 1 relation of a part inside · [`api/src/Controller/TicketController.php:6`](../../../../../../api/src/Controller/TicketController.php#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app__api__src___Pc_Pontroller___Pt_Picket_Pc_Pontroller_T2ephp["PHP file TicketController.php"]:::this
  php_app__api__src___Pm_Pessage["Messenger messages Message"]:::outside
  php_app__api__src___Pr_Pepository["Doctrine repositories Repository"]:::outside
  php_app__api__src___Pc_Pontroller___Pt_Picket_Pc_Pontroller_T2ephp --> php_app__api__src___Pm_Pessage
  php_app__api__src___Pc_Pontroller___Pt_Picket_Pc_Pontroller_T2ephp --> php_app__api__src___Pr_Pepository
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
