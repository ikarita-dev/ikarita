---
type: Part
title: "Symfony controllers api/src/Controller"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Symfony app `api`](../../api.md) › [folder `api/src`](../src.md) › Symfony controllers `api/src/Controller`

# Symfony controllers `api/src/Controller`

- Kind: Symfony controllers
- Code: [`api/src/Controller/TicketController.php`](../../../../../api/src/Controller/TicketController.php)

## What it does

No description yet.

## Entry points and pages

- REST `POST /tickets/{id}/close` · [PHP file `api/src/Controller/TicketController.php`](+c+ontroller/+t+icket+c+ontroller~2ephp.md) · [`api/src/Controller/TicketController.php:22`](../../../../../api/src/Controller/TicketController.php#L22)
- Page `ticket/show.html.twig` · [PHP file `api/src/Controller/TicketController.php`](+c+ontroller/+t+icket+c+ontroller~2ephp.md) · [`api/templates/ticket/show.html.twig`](../../../../../api/templates/ticket/show.html.twig)

## Uses

- [Messenger messages `api/src/Message`](+m+essage.md) · exact · 1 relation of a part inside · [`api/src/Controller/TicketController.php:5`](../../../../../api/src/Controller/TicketController.php#L5)
- [Doctrine repositories `api/src/Repository`](+r+epository.md) · exact · 1 relation of a part inside · [`api/src/Controller/TicketController.php:6`](../../../../../api/src/Controller/TicketController.php#L6)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app__api__src___Pc_Pontroller["Symfony controllers Controller"]:::this
  php_app__api__src___Pm_Pessage["Messenger messages Message"]
  php_app__api__src___Pr_Pepository["Doctrine repositories Repository"]
  php_app__api__src___Pc_Pontroller --> php_app__api__src___Pm_Pessage
  php_app__api__src___Pc_Pontroller --> php_app__api__src___Pr_Pepository
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  php_app__api__src___Pm_Pessage["Messenger messages Message"]:::outside
  php_app__api__src___Pr_Pepository["Doctrine repositories Repository"]:::outside
  subgraph php_app__api__src___Pc_Pontroller ["Symfony controllers Controller"]
    php_app__api__src___Pc_Pontroller___Pt_Picket_Pc_Pontroller_T2ephp["PHP file TicketController.php"]
  end
  php_app__api__src___Pc_Pontroller___Pt_Picket_Pc_Pontroller_T2ephp --> php_app__api__src___Pm_Pessage
  php_app__api__src___Pc_Pontroller___Pt_Picket_Pc_Pontroller_T2ephp --> php_app__api__src___Pr_Pepository
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `api/src/Controller/TicketController.php`](+c+ontroller/+t+icket+c+ontroller~2ephp.md) · Shows the tickets to the agents. · uses 2, used by 0
