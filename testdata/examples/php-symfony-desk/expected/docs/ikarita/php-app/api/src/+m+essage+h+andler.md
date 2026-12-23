---
type: Part
title: "message handlers api/src/MessageHandler"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Symfony app `api`](../../api.md) › [folder `api/src`](../src.md) › message handlers `api/src/MessageHandler`

# message handlers `api/src/MessageHandler`

- Kind: message handlers
- Code: [`api/src/MessageHandler/CloseTicketHandler.php`](../../../../../api/src/MessageHandler/CloseTicketHandler.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Messenger messages `api/src/Message`](+m+essage.md) · exact · 1 relation of a part inside · [`api/src/MessageHandler/CloseTicketHandler.php:5`](../../../../../api/src/MessageHandler/CloseTicketHandler.php#L5)
- [Doctrine repositories `api/src/Repository`](+r+epository.md) · exact · 1 relation of a part inside · [`api/src/MessageHandler/CloseTicketHandler.php:6`](../../../../../api/src/MessageHandler/CloseTicketHandler.php#L6)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app__api__src___Pm_Pessage["Messenger messages Message"]
  php_app__api__src___Pm_Pessage_Ph_Pandler["message handlers MessageHandler"]:::this
  php_app__api__src___Pr_Pepository["Doctrine repositories Repository"]
  php_app__api__src___Pm_Pessage_Ph_Pandler --> php_app__api__src___Pm_Pessage
  php_app__api__src___Pm_Pessage_Ph_Pandler --> php_app__api__src___Pr_Pepository
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  php_app__api__src___Pm_Pessage["Messenger messages Message"]:::outside
  php_app__api__src___Pr_Pepository["Doctrine repositories Repository"]:::outside
  subgraph php_app__api__src___Pm_Pessage_Ph_Pandler ["message handlers MessageHandler"]
    php_app__api__src___Pm_Pessage_Ph_Pandler___Pc_Plose_Pt_Picket_Ph_Pandler_T2ephp["PHP file CloseTicketHandler.php"]
  end
  php_app__api__src___Pm_Pessage_Ph_Pandler___Pc_Plose_Pt_Picket_Ph_Pandler_T2ephp --> php_app__api__src___Pm_Pessage
  php_app__api__src___Pm_Pessage_Ph_Pandler___Pc_Plose_Pt_Picket_Ph_Pandler_T2ephp --> php_app__api__src___Pr_Pepository
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `api/src/MessageHandler/CloseTicketHandler.php`](+m+essage+h+andler/+c+lose+t+icket+h+andler~2ephp.md) · Closes the ticket and tells the customer. · uses 2, used by 0
