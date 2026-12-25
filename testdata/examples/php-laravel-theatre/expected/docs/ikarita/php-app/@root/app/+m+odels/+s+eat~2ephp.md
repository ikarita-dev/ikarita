---
type: Part
title: "PHP file app/Models/Seat.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `theatre`](../../../@root.md) › [folder `app`](../../app.md) › [Eloquent models `app/Models`](../+m+odels.md) › PHP file `app/Models/Seat.php`

# PHP file `app/Models/Seat.php`

- Kind: PHP file
- Code: [`app/Models/Seat.php`](../../../../../../app/Models/Seat.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../data-store/database-mysql.md) · exact · package `laravel/framework` · [`app/Models/Seat.php:5`](../../../../../../app/Models/Seat.php#L5)
- [PHP file `app/Models/Stage.php`](+s+tage~2ephp.md) · exact · class `App\Models\Stage` · [`app/Models/Seat.php:12`](../../../../../../app/Models/Seat.php#L12)

## Used by

- [PHP file `app/Models/Show.php`](+s+how~2ephp.md) · exact · class `App\Models\Seat` · [`app/Models/Show.php:17`](../../../../../../app/Models/Show.php#L17)
- [folder `app/Http`](../+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/ShowController.php:5`](../../../../../../app/Http/Controllers/ShowController.php#L5)

Indirect: 3 more parts, through the parts above.

## Addresses to check

- `/report/seats`

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__app___Pm_Podels___Ps_Peat_T2ephp["PHP file Seat.php"]:::this
  php_app___Aroot__app___Pm_Podels___Ps_Phow_T2ephp["PHP file Show.php"]
  php_app___Aroot__app___Pm_Podels___Ps_Ptage_T2ephp["PHP file Stage.php"]
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Podels___Ps_Peat_T2ephp --> data_store__database_mysql
  php_app___Aroot__app___Pm_Podels___Ps_Peat_T2ephp --> php_app___Aroot__app___Pm_Podels___Ps_Ptage_T2ephp
  php_app___Aroot__app___Pm_Podels___Ps_Phow_T2ephp --> php_app___Aroot__app___Pm_Podels___Ps_Peat_T2ephp
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels___Ps_Peat_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
