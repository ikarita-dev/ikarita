---
type: Part
title: "PHP file app/Models/Customer.php"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `shop`](../../../@root.md) › [folder `app`](../../app.md) › [Eloquent models `app/Models`](../+m+odels.md) › PHP file `app/Models/Customer.php`

# PHP file `app/Models/Customer.php`

- Kind: PHP file
- Code: [`app/Models/Customer.php`](../../../../../../app/Models/Customer.php)

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit 84036fe.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../data-store/database-mysql.md) · exact · package `laravel/framework` · [`app/Models/Customer.php:5`](../../../../../../app/Models/Customer.php#L5)
- [PHP file `app/Models/Order.php`](+o+rder~2ephp.md) · exact · class `App\Models\Order` · [`app/Models/Customer.php:12`](../../../../../../app/Models/Customer.php#L12)

Indirect: 1 more part, through the parts above.

## Used by

- [PHP file `app/Models/Order.php`](+o+rder~2ephp.md) · exact · class `App\Models\Customer` · [`app/Models/Order.php:20`](../../../../../../app/Models/Order.php#L20)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__app___Pm_Podels___Pc_Pustomer_T2ephp["PHP file Customer.php"]:::this
  php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp["PHP file Order.php"]
  php_app___Aroot__app___Pm_Podels___Pc_Pustomer_T2ephp --> data_store__database_mysql
  php_app___Aroot__app___Pm_Podels___Pc_Pustomer_T2ephp --> php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp
  php_app___Aroot__app___Pm_Podels___Po_Prder_T2ephp --> php_app___Aroot__app___Pm_Podels___Pc_Pustomer_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
