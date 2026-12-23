---
type: Part
title: "PHP file api/src/MessageHandler/CloseTicketHandler.php"
description: "Closes the ticket and tells the customer."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Symfony app `api`](../../../api.md) › [folder `api/src`](../../src.md) › [message handlers `api/src/MessageHandler`](../+m+essage+h+andler.md) › PHP file `api/src/MessageHandler/CloseTicketHandler.php`

# PHP file `api/src/MessageHandler/CloseTicketHandler.php`

- Kind: PHP file
- Code: [`api/src/MessageHandler/CloseTicketHandler.php`](../../../../../../api/src/MessageHandler/CloseTicketHandler.php)

## What it does

> Closes the ticket and tells the customer.

## Entry points and pages

None.

## Uses

- [Messenger messages `api/src/Message`](../+m+essage.md) · exact · 1 relation of a part inside · [`api/src/MessageHandler/CloseTicketHandler.php:5`](../../../../../../api/src/MessageHandler/CloseTicketHandler.php#L5)
- [Doctrine repositories `api/src/Repository`](../+r+epository.md) · exact · 1 relation of a part inside · [`api/src/MessageHandler/CloseTicketHandler.php:6`](../../../../../../api/src/MessageHandler/CloseTicketHandler.php#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app__api__src___Pm_Pessage_Ph_Pandler___Pc_Plose_Pt_Picket_Ph_Pandler_T2ephp["PHP file CloseTicketHandler.php"]:::this
  php_app__api__src___Pm_Pessage["Messenger messages Message"]:::outside
  php_app__api__src___Pr_Pepository["Doctrine repositories Repository"]:::outside
  php_app__api__src___Pm_Pessage_Ph_Pandler___Pc_Plose_Pt_Picket_Ph_Pandler_T2ephp --> php_app__api__src___Pm_Pessage
  php_app__api__src___Pm_Pessage_Ph_Pandler___Pc_Plose_Pt_Picket_Ph_Pandler_T2ephp --> php_app__api__src___Pr_Pepository
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
