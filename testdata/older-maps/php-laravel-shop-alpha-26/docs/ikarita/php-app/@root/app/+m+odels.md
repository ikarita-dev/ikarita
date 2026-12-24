---
type: Part
title: "Eloquent models app/Models"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `shop`](../../@root.md) › [folder `app`](../app.md) › Eloquent models `app/Models`

# Eloquent models `app/Models`

- Kind: Eloquent models
- Code: [`app/Models/Customer.php`](../../../../../app/Models/Customer.php)

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit 84036fe.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../data-store/database-mysql.md) · exact · 2 relations of parts inside · [`app/Models/Customer.php:5`](../../../../../app/Models/Customer.php#L5)
- [folder `app/Observers`](+o+bservers.md) · exact · 1 relation of a part inside · [`app/Models/Order.php:5`](../../../../../app/Models/Order.php#L5)

## Used by

- [Laravel events `app/Events`](+e+vents.md) · exact · 1 relation of a part inside · [`app/Events/OrderPaid.php:5`](../../../../../app/Events/OrderPaid.php#L5)
- [folder `app/Http`](+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:6`](../../../../../app/Http/Controllers/OrderController.php#L6)
- [folder `app/Observers`](+o+bservers.md) · exact · 1 relation of a part inside · [`app/Observers/OrderObserver.php:5`](../../../../../app/Observers/OrderObserver.php#L5)
- [folder `app/Services`](+s+ervices.md) · exact · 2 relations of parts inside · [`app/Services/Billing/Receipt.php:5`](../../../../../app/Services/Billing/Receipt.php#L5)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__app___Pe_Pvents["Laravel events Events"]
  php_app___Aroot__app___Ph_Pttp["folder Http"]
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::this
  php_app___Aroot__app___Po_Pbservers["folder Observers"]
  php_app___Aroot__app___Ps_Pervices["folder Services"]
  php_app___Aroot__app___Pe_Pvents --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Pm_Podels --> data_store__database_mysql
  php_app___Aroot__app___Pm_Podels --> php_app___Aroot__app___Po_Pbservers
  php_app___Aroot__app___Po_Pbservers --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ps_Pervices --> php_app___Aroot__app___Pm_Podels
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 5 related parts outside and 9 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__app___Pe_Pvents["Laravel events Events"]:::outside
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Po_Pbservers["folder Observers"]:::outside
  php_app___Aroot__app___Ps_Pervices["folder Services"]:::outside
  subgraph php_app___Aroot__app___Pm_Podels ["Eloquent models Models"]
    php_app___Aroot__app___Pm_Podels___Pc_Pustomer_T2ephp["PHP file Customer.php"]
    php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp["PHP file Order.php"]
  end
  php_app___Aroot__app___Pm_Podels___Pc_Pustomer_T2ephp --> data_store__database_mysql
  php_app___Aroot__app___Pm_Podels___Pc_Pustomer_T2ephp --> php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp
  php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp --> data_store__database_mysql
  php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp --> php_app___Aroot__app___Pm_Podels___Pc_Pustomer_T2ephp
  php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp --> php_app___Aroot__app___Po_Pbservers
  php_app___Aroot__app___Pe_Pvents --> php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp
  php_app___Aroot__app___Po_Pbservers --> php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp
  php_app___Aroot__app___Ps_Pervices --> php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Models/Customer.php`](+m+odels/+c+ustomer~2ephp.md) · Text of this part for the test. · uses 2, used by 1

### Row 2

- [PHP file `app/Models/Order.php`](+m+odels/+o+rder~2ephp.md) · Text of this part for the test. · uses 3, used by 5
