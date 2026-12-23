---
type: Part
title: "folder api/src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Symfony app `api`](../api.md) › folder `api/src`

# folder `api/src`

- Kind: folder
- Code: [`api/src/Controller/TicketController.php`](../../../../api/src/Controller/TicketController.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 6 parts inside, 0 related parts outside and 6 relations.

```mermaid
flowchart TB
  subgraph php_app__api__src ["folder src"]
    php_app__api__src___Pk_Pernel_T2ephp["PHP file Kernel.php"]
    php_app__api__src___Pc_Pontroller["Symfony controllers Controller"]
    php_app__api__src___Pe_Pntity["Doctrine entities Entity"]
    php_app__api__src___Pm_Pessage["Messenger messages Message"]
    php_app__api__src___Pm_Pessage_Ph_Pandler["message handlers MessageHandler"]
    php_app__api__src___Pr_Pepository["Doctrine repositories Repository"]
  end
  php_app__api__src___Pc_Pontroller --> php_app__api__src___Pm_Pessage
  php_app__api__src___Pc_Pontroller --> php_app__api__src___Pr_Pepository
  php_app__api__src___Pe_Pntity --> php_app__api__src___Pr_Pepository
  php_app__api__src___Pm_Pessage_Ph_Pandler --> php_app__api__src___Pm_Pessage
  php_app__api__src___Pm_Pessage_Ph_Pandler --> php_app__api__src___Pr_Pepository
  php_app__api__src___Pr_Pepository --> php_app__api__src___Pe_Pntity
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `api/src/Kernel.php`](src/+k+ernel~2ephp.md) · No description yet. · uses 0, used by 0
- [Symfony controllers `api/src/Controller`](src/+c+ontroller.md) · No description yet. · uses 2, used by 0
- [message handlers `api/src/MessageHandler`](src/+m+essage+h+andler.md) · No description yet. · uses 2, used by 0

### Row 2

- [Doctrine entities `api/src/Entity`](src/+e+ntity.md) · No description yet. · uses 1, used by 1
- [Messenger messages `api/src/Message`](src/+m+essage.md) · No description yet. · uses 0, used by 2
- [Doctrine repositories `api/src/Repository`](src/+r+epository.md) · No description yet. · uses 1, used by 3
