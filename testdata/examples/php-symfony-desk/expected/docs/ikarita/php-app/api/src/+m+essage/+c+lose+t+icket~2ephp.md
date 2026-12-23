---
type: Part
title: "PHP file api/src/Message/CloseTicket.php"
description: "Asks the queue to close a ticket."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Symfony app `api`](../../../api.md) › [folder `api/src`](../../src.md) › [Messenger messages `api/src/Message`](../+m+essage.md) › PHP file `api/src/Message/CloseTicket.php`

# PHP file `api/src/Message/CloseTicket.php`

- Kind: PHP file
- Code: [`api/src/Message/CloseTicket.php`](../../../../../../api/src/Message/CloseTicket.php)

## What it does

> Asks the queue to close a ticket.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Symfony controllers `api/src/Controller`](../+c+ontroller.md) · exact · 1 relation of a part inside · [`api/src/Controller/TicketController.php:5`](../../../../../../api/src/Controller/TicketController.php#L5)
- [message handlers `api/src/MessageHandler`](../+m+essage+h+andler.md) · exact · 1 relation of a part inside · [`api/src/MessageHandler/CloseTicketHandler.php:5`](../../../../../../api/src/MessageHandler/CloseTicketHandler.php#L5)

## Neighbours

```mermaid
flowchart TB
  php_app__api__src___Pm_Pessage___Pc_Plose_Pt_Picket_T2ephp["PHP file CloseTicket.php"]:::this
  php_app__api__src___Pc_Pontroller["Symfony controllers Controller"]:::outside
  php_app__api__src___Pm_Pessage_Ph_Pandler["message handlers MessageHandler"]:::outside
  php_app__api__src___Pc_Pontroller --> php_app__api__src___Pm_Pessage___Pc_Plose_Pt_Picket_T2ephp
  php_app__api__src___Pm_Pessage_Ph_Pandler --> php_app__api__src___Pm_Pessage___Pc_Plose_Pt_Picket_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
