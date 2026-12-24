---
type: Part
title: "Messenger messages src/Message"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Symfony app `bikes`](../../@root.md) › [folder `src`](../src.md) › Messenger messages `src/Message`

# Messenger messages `src/Message`

- Kind: Messenger messages
- Code: [`src/Message/CountBikes.php`](../../../../../src/Message/CountBikes.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [PHP file `src/MainSchedule.php`](+m+ain+s+chedule~2ephp.md) · exact · 1 relation of a part inside · [`src/MainSchedule.php:5`](../../../../../src/MainSchedule.php#L5)
- [message handlers `src/MessageHandler`](+m+essage+h+andler.md) · exact · 1 relation of a part inside · [`src/MessageHandler/CountBikesHandler.php:5`](../../../../../src/MessageHandler/CountBikesHandler.php#L5)
- [Symfony schedule `CountBikes`](../../../job/symfony-schedule-+c+ount+b+ikes.md) · exact · 1 relation of a part inside · [`src/MainSchedule.php:22`](../../../../../src/MainSchedule.php#L22)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src___Pm_Pain_Ps_Pchedule_T2ephp["PHP file MainSchedule.php"]
  php_app___Aroot__src___Pm_Pessage["Messenger messages Message"]:::this
  php_app___Aroot__src___Pm_Pessage_Ph_Pandler["message handlers MessageHandler"]
  job__symfony_schedule__Pc_Pount_Pb_Pikes>"Symfony schedule CountBikes"]:::outside
  php_app___Aroot__src___Pm_Pain_Ps_Pchedule_T2ephp --> php_app___Aroot__src___Pm_Pessage
  php_app___Aroot__src___Pm_Pessage_Ph_Pandler --> php_app___Aroot__src___Pm_Pessage
  job__symfony_schedule__Pc_Pount_Pb_Pikes --> php_app___Aroot__src___Pm_Pessage
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  php_app___Aroot__src___Pm_Pain_Ps_Pchedule_T2ephp["PHP file MainSchedule.php"]:::outside
  php_app___Aroot__src___Pm_Pessage_Ph_Pandler["message handlers MessageHandler"]:::outside
  job__symfony_schedule__Pc_Pount_Pb_Pikes>"Symfony schedule CountBikes"]:::outside
  subgraph php_app___Aroot__src___Pm_Pessage ["Messenger messages Message"]
    php_app___Aroot__src___Pm_Pessage___Pc_Pount_Pb_Pikes_T2ephp["PHP file CountBikes.php"]
  end
  php_app___Aroot__src___Pm_Pain_Ps_Pchedule_T2ephp --> php_app___Aroot__src___Pm_Pessage___Pc_Pount_Pb_Pikes_T2ephp
  php_app___Aroot__src___Pm_Pessage_Ph_Pandler --> php_app___Aroot__src___Pm_Pessage___Pc_Pount_Pb_Pikes_T2ephp
  job__symfony_schedule__Pc_Pount_Pb_Pikes --> php_app___Aroot__src___Pm_Pessage___Pc_Pount_Pb_Pikes_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Message/CountBikes.php`](+m+essage/+c+ount+b+ikes~2ephp.md) · Asks for the number of the bikes at each place. · uses 0, used by 3
