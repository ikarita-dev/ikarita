---
type: Part
title: "Artisan commands app/Console/Commands"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `bakery`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/Console`](../+c+onsole.md) › Artisan commands `app/Console/Commands`

# Artisan commands `app/Console/Commands`

- Kind: Artisan commands
- Code: [`app/Console/Commands/CloseOrders.php`](../../../../../../app/Console/Commands/CloseOrders.php)

## What it does

No description yet.

## Entry points and pages

- CLI `orders:close` · [PHP file `app/Console/Commands/CloseOrders.php`](+c+ommands/+c+lose+o+rders~2ephp.md) · [`app/Console/Commands/CloseOrders.php:11`](../../../../../../app/Console/Commands/CloseOrders.php#L11)
- CLI `oven:heat` · [PHP file `app/Console/Commands/HeatOven.php`](+c+ommands/+h+eat+o+ven~2ephp.md) · [`app/Console/Commands/HeatOven.php:9`](../../../../../../app/Console/Commands/HeatOven.php#L9)

## Uses

- [Eloquent models `app/Models`](../+m+odels.md) · exact · 1 relation of a part inside · [`app/Console/Commands/CloseOrders.php:5`](../../../../../../app/Console/Commands/CloseOrders.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pc_Ponsole___Pc_Pommands["Artisan commands Commands"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__app___Pc_Ponsole___Pc_Pommands --> php_app___Aroot__app___Pm_Podels
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  subgraph php_app___Aroot__app___Pc_Ponsole___Pc_Pommands ["Artisan commands Commands"]
    php_app___Aroot__app___Pc_Ponsole___Pc_Pommands___Pc_Plose_Po_Prders_T2ephp["PHP file CloseOrders.php"]
    php_app___Aroot__app___Pc_Ponsole___Pc_Pommands___Ph_Peat_Po_Pven_T2ephp["PHP file HeatOven.php"]
  end
  php_app___Aroot__app___Pc_Ponsole___Pc_Pommands___Pc_Plose_Po_Prders_T2ephp --> php_app___Aroot__app___Pm_Podels
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Console/Commands/CloseOrders.php`](+c+ommands/+c+lose+o+rders~2ephp.md) · Closes each order that nobody paid for a week. · uses 1, used by 0
- [PHP file `app/Console/Commands/HeatOven.php`](+c+ommands/+h+eat+o+ven~2ephp.md) · No description yet. · uses 0, used by 0
