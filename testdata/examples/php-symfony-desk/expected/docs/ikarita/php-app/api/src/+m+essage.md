---
type: Part
title: "Messenger messages api/src/Message"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Symfony app `api`](../../api.md) › [folder `api/src`](../src.md) › Messenger messages `api/src/Message`

# Messenger messages `api/src/Message`

- Kind: Messenger messages
- Code: [`api/src/Message/CloseTicket.php`](../../../../../api/src/Message/CloseTicket.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Symfony controllers `api/src/Controller`](+c+ontroller.md) · exact · 1 relation of a part inside · [`api/src/Controller/TicketController.php:5`](../../../../../api/src/Controller/TicketController.php#L5)
- [message handlers `api/src/MessageHandler`](+m+essage+h+andler.md) · exact · 1 relation of a part inside · [`api/src/MessageHandler/CloseTicketHandler.php:5`](../../../../../api/src/MessageHandler/CloseTicketHandler.php#L5)

## Neighbours

```mermaid
flowchart TB
  php_app__api__src___Pc_Pontroller["Symfony controllers Controller"]
  php_app__api__src___Pm_Pessage["Messenger messages Message"]:::this
  php_app__api__src___Pm_Pessage_Ph_Pandler["message handlers MessageHandler"]
  php_app__api__src___Pc_Pontroller --> php_app__api__src___Pm_Pessage
  php_app__api__src___Pm_Pessage_Ph_Pandler --> php_app__api__src___Pm_Pessage
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  php_app__api__src___Pc_Pontroller["Symfony controllers Controller"]:::outside
  php_app__api__src___Pm_Pessage_Ph_Pandler["message handlers MessageHandler"]:::outside
  subgraph php_app__api__src___Pm_Pessage ["Messenger messages Message"]
    php_app__api__src___Pm_Pessage___Pc_Plose_Pt_Picket_T2ephp["PHP file CloseTicket.php"]
  end
  php_app__api__src___Pc_Pontroller --> php_app__api__src___Pm_Pessage___Pc_Plose_Pt_Picket_T2ephp
  php_app__api__src___Pm_Pessage_Ph_Pandler --> php_app__api__src___Pm_Pessage___Pc_Plose_Pt_Picket_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `api/src/Message/CloseTicket.php`](+m+essage/+c+lose+t+icket~2ephp.md) · Asks the queue to close a ticket. · uses 0, used by 2
