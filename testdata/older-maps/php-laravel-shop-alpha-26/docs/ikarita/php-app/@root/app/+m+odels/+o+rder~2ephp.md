---
type: Part
title: "PHP file app/Models/Order.php"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `shop`](../../../@root.md) › [folder `app`](../../app.md) › [Eloquent models `app/Models`](../+m+odels.md) › PHP file `app/Models/Order.php`

# PHP file `app/Models/Order.php`

- Kind: PHP file
- Code: [`app/Models/Order.php`](../../../../../../app/Models/Order.php)

## What it does

The description file:

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit 84036fe.

The doc comment:

> One purchase of a customer: its lines, its total and its state.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../data-store/database-mysql.md) · exact · package `laravel/framework` · [`app/Models/Order.php:6`](../../../../../../app/Models/Order.php#L6)
- [PHP file `app/Models/Customer.php`](+c+ustomer~2ephp.md) · exact · class `App\Models\Customer` · [`app/Models/Order.php:20`](../../../../../../app/Models/Order.php#L20)
- [folder `app/Observers`](../+o+bservers.md) · exact · 1 relation of a part inside · [`app/Models/Order.php:5`](../../../../../../app/Models/Order.php#L5)

## Used by

- [PHP file `app/Models/Customer.php`](+c+ustomer~2ephp.md) · exact · class `App\Models\Order` · [`app/Models/Customer.php:12`](../../../../../../app/Models/Customer.php#L12)
- [Laravel events `app/Events`](../+e+vents.md) · exact · 1 relation of a part inside · [`app/Events/OrderPaid.php:5`](../../../../../../app/Events/OrderPaid.php#L5)
- [folder `app/Http`](../+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:6`](../../../../../../app/Http/Controllers/OrderController.php#L6)
- [folder `app/Observers`](../+o+bservers.md) · exact · 1 relation of a part inside · [`app/Observers/OrderObserver.php:5`](../../../../../../app/Observers/OrderObserver.php#L5)
- [folder `app/Services`](../+s+ervices.md) · exact · 2 relations of parts inside · [`app/Services/Billing/Receipt.php:5`](../../../../../../app/Services/Billing/Receipt.php#L5)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__app___Pm_Podels___Pc_Pustomer_T2ephp["PHP file Customer.php"]
  php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp["PHP file Order.php"]:::this
  php_app___Aroot__app___Pe_Pvents["Laravel events Events"]:::outside
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Po_Pbservers["folder Observers"]:::outside
  php_app___Aroot__app___Ps_Pervices["folder Services"]:::outside
  php_app___Aroot__app___Pm_Podels___Pc_Pustomer_T2ephp --> php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp
  php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp --> data_store__database_mysql
  php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp --> php_app___Aroot__app___Pm_Podels___Pc_Pustomer_T2ephp
  php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp --> php_app___Aroot__app___Po_Pbservers
  php_app___Aroot__app___Pe_Pvents --> php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp
  php_app___Aroot__app___Po_Pbservers --> php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp
  php_app___Aroot__app___Ps_Pervices --> php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
