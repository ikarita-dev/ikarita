---
type: Part
title: "folder app/Console"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `bakery`](../../@root.md) › [folder `app`](../app.md) › folder `app/Console`

# folder `app/Console`

- Kind: folder
- Code: [`app/Console/Commands/CloseOrders.php`](../../../../../app/Console/Commands/CloseOrders.php)

## What it does

No description yet.

## Entry points and pages

- CLI `orders:close` · [PHP file `app/Console/Commands/CloseOrders.php`](+c+onsole/+c+ommands/+c+lose+o+rders~2ephp.md) · [`app/Console/Commands/CloseOrders.php:11`](../../../../../app/Console/Commands/CloseOrders.php#L11)
- CLI `oven:heat` · [PHP file `app/Console/Commands/HeatOven.php`](+c+onsole/+c+ommands/+h+eat+o+ven~2ephp.md) · [`app/Console/Commands/HeatOven.php:9`](../../../../../app/Console/Commands/HeatOven.php#L9)

## Uses

- [Eloquent models `app/Models`](+m+odels.md) · exact · 1 relation of a part inside · [`app/Console/Commands/CloseOrders.php:5`](../../../../../app/Console/Commands/CloseOrders.php#L5)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pc_Ponsole["folder Console"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]
  php_app___Aroot__app___Pc_Ponsole --> php_app___Aroot__app___Pm_Podels
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  subgraph php_app___Aroot__app___Pc_Ponsole ["folder Console"]
    php_app___Aroot__app___Pc_Ponsole___Pc_Pommands["Artisan commands Commands"]
  end
  php_app___Aroot__app___Pc_Ponsole___Pc_Pommands --> php_app___Aroot__app___Pm_Podels
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Artisan commands `app/Console/Commands`](+c+onsole/+c+ommands.md) · No description yet. · uses 1, used by 0
