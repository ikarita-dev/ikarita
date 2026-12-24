---
type: Part
title: "PHP file app/Models/Order.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `bakery`](../../../@root.md) › [folder `app`](../../app.md) › [Eloquent models `app/Models`](../+m+odels.md) › PHP file `app/Models/Order.php`

# PHP file `app/Models/Order.php`

- Kind: PHP file
- Code: [`app/Models/Order.php`](../../../../../../app/Models/Order.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../../data-store/database-postgresql.md) · exact · package `laravel/framework` · [`app/Models/Order.php:5`](../../../../../../app/Models/Order.php#L5)

## Used by

- [folder `app/Console`](../+c+onsole.md) · exact · 1 relation of a part inside · [`app/Console/Commands/CloseOrders.php:5`](../../../../../../app/Console/Commands/CloseOrders.php#L5)
- [folder `app/Http`](../+h+ttp.md) · exact · 3 relations of parts inside · [`app/Http/Controllers/Admin/OrderController.php:6`](../../../../../../app/Http/Controllers/Admin/OrderController.php#L6)
- [Laravel mails `app/Mail`](../+m+ail.md) · exact · 1 relation of a part inside · [`app/Mail/OrderPaid.php:5`](../../../../../../app/Mail/OrderPaid.php#L5)

## Addresses to check

- `/admin/orders`, `/admin/orders/{order}`, `/line-items/{line_item}`, `/orders`, `/orders/{order}`, `/pay/{order}/{step?}`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp["PHP file Order.php"]:::this
  php_app___Aroot__app___Pc_Ponsole["folder Console"]:::outside
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Pail["Laravel mails Mail"]:::outside
  php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp --> data_store__database_postgresql
  php_app___Aroot__app___Pc_Ponsole --> php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp
  php_app___Aroot__app___Pm_Pail --> php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
