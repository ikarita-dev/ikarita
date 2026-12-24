---
type: Part
title: "Eloquent models app/Models"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `bakery`](../../@root.md) › [folder `app`](../app.md) › Eloquent models `app/Models`

# Eloquent models `app/Models`

- Kind: Eloquent models
- Code: [`app/Models/Cake.php`](../../../../../app/Models/Cake.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · 2 relations of parts inside · [`app/Models/Cake.php:5`](../../../../../app/Models/Cake.php#L5)

## Used by

- [folder `app/Console`](+c+onsole.md) · exact · 1 relation of a part inside · [`app/Console/Commands/CloseOrders.php:5`](../../../../../app/Console/Commands/CloseOrders.php#L5)
- [folder `app/Http`](+h+ttp.md) · exact · 4 relations of parts inside · [`app/Http/Controllers/Admin/OrderController.php:6`](../../../../../app/Http/Controllers/Admin/OrderController.php#L6)
- [Laravel mails `app/Mail`](+m+ail.md) · exact · 1 relation of a part inside · [`app/Mail/OrderPaid.php:5`](../../../../../app/Mail/OrderPaid.php#L5)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app___Aroot__app___Pc_Ponsole["folder Console"]
  php_app___Aroot__app___Ph_Pttp["folder Http"]
  php_app___Aroot__app___Pm_Pail["Laravel mails Mail"]
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::this
  php_app___Aroot__app___Pc_Ponsole --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Pm_Pail --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Pm_Podels --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 4 related parts outside and 6 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app___Aroot__app___Pc_Ponsole["folder Console"]:::outside
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Pail["Laravel mails Mail"]:::outside
  subgraph php_app___Aroot__app___Pm_Podels ["Eloquent models Models"]
    php_app___Aroot__app___Pm_Podels___Pc_Pake_T2ephp["PHP file Cake.php"]
    php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp["PHP file Order.php"]
  end
  php_app___Aroot__app___Pm_Podels___Pc_Pake_T2ephp --> data_store__database_postgresql
  php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp --> data_store__database_postgresql
  php_app___Aroot__app___Pc_Ponsole --> php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels___Pc_Pake_T2ephp
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp
  php_app___Aroot__app___Pm_Pail --> php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Models/Cake.php`](+m+odels/+c+ake~2ephp.md) · No description yet. · uses 1, used by 1
- [PHP file `app/Models/Order.php`](+m+odels/+o+rder~2ephp.md) · No description yet. · uses 1, used by 3
