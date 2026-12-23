---
type: Part
title: "PHP file app/Console/Commands/CloseOrders.php"
description: "Closes each order that nobody paid for a week."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `bakery`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Console`](../../+c+onsole.md) › [Artisan commands `app/Console/Commands`](../+c+ommands.md) › PHP file `app/Console/Commands/CloseOrders.php`

# PHP file `app/Console/Commands/CloseOrders.php`

- Kind: PHP file
- Code: [`app/Console/Commands/CloseOrders.php`](../../../../../../../app/Console/Commands/CloseOrders.php)

## What it does

> Closes each order that nobody paid for a week.

## Entry points and pages

- CLI `orders:close` · [`app/Console/Commands/CloseOrders.php:11`](../../../../../../../app/Console/Commands/CloseOrders.php#L11)

## Uses

- [Eloquent models `app/Models`](../../+m+odels.md) · exact · 1 relation of a part inside · [`app/Console/Commands/CloseOrders.php:5`](../../../../../../../app/Console/Commands/CloseOrders.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pc_Ponsole___Pc_Pommands___Pc_Plose_Po_Prders_T2ephp["PHP file CloseOrders.php"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__app___Pc_Ponsole___Pc_Pommands___Pc_Plose_Po_Prders_T2ephp --> php_app___Aroot__app___Pm_Podels
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
