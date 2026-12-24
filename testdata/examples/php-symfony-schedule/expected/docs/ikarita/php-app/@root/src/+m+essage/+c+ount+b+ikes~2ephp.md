---
type: Part
title: "PHP file src/Message/CountBikes.php"
description: "Asks for the number of the bikes at each place."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Symfony app `bikes`](../../../@root.md) › [folder `src`](../../src.md) › [Messenger messages `src/Message`](../+m+essage.md) › PHP file `src/Message/CountBikes.php`

# PHP file `src/Message/CountBikes.php`

- Kind: PHP file
- Code: [`src/Message/CountBikes.php`](../../../../../../src/Message/CountBikes.php)

## What it does

> Asks for the number of the bikes at each place.

## Entry points and pages

None.

## Uses

None.

## Used by

- [PHP file `src/MainSchedule.php`](../+m+ain+s+chedule~2ephp.md) · exact · class `App\Message\CountBikes` · [`src/MainSchedule.php:5`](../../../../../../src/MainSchedule.php#L5)
- [message handlers `src/MessageHandler`](../+m+essage+h+andler.md) · exact · 1 relation of a part inside · [`src/MessageHandler/CountBikesHandler.php:5`](../../../../../../src/MessageHandler/CountBikesHandler.php#L5)
- [Symfony schedule `CountBikes`](../../../../job/symfony-schedule-+c+ount+b+ikes.md) · exact · runs `App\Message\CountBikes` · [`src/MainSchedule.php:22`](../../../../../../src/MainSchedule.php#L22)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src___Pm_Pain_Ps_Pchedule_T2ephp["PHP file MainSchedule.php"]:::outside
  php_app___Aroot__src___Pm_Pessage___Pc_Pount_Pb_Pikes_T2ephp["PHP file CountBikes.php"]:::this
  php_app___Aroot__src___Pm_Pessage_Ph_Pandler["message handlers MessageHandler"]:::outside
  job__symfony_schedule__Pc_Pount_Pb_Pikes>"Symfony schedule CountBikes"]:::outside
  php_app___Aroot__src___Pm_Pain_Ps_Pchedule_T2ephp --> php_app___Aroot__src___Pm_Pessage___Pc_Pount_Pb_Pikes_T2ephp
  php_app___Aroot__src___Pm_Pessage_Ph_Pandler --> php_app___Aroot__src___Pm_Pessage___Pc_Pount_Pb_Pikes_T2ephp
  job__symfony_schedule__Pc_Pount_Pb_Pikes --> php_app___Aroot__src___Pm_Pessage___Pc_Pount_Pb_Pikes_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
