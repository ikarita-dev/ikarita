---
type: Part
title: "PHP file app/Models/Tag.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `theatre`](../../../@root.md) › [folder `app`](../../app.md) › [Eloquent models `app/Models`](../+m+odels.md) › PHP file `app/Models/Tag.php`

# PHP file `app/Models/Tag.php`

- Kind: PHP file
- Code: [`app/Models/Tag.php`](../../../../../../app/Models/Tag.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../data-store/database-mysql.md) · exact · package `laravel/framework` · [`app/Models/Tag.php:5`](../../../../../../app/Models/Tag.php#L5)

## Used by

- [PHP file `app/Models/Show.php`](+s+how~2ephp.md) · exact · class `App\Models\Tag` · [`app/Models/Show.php:27`](../../../../../../app/Models/Show.php#L27)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__app___Pm_Podels___Ps_Phow_T2ephp["PHP file Show.php"]
  php_app___Aroot__app___Pm_Podels___Pt_Pag_T2ephp["PHP file Tag.php"]:::this
  php_app___Aroot__app___Pm_Podels___Ps_Phow_T2ephp --> php_app___Aroot__app___Pm_Podels___Pt_Pag_T2ephp
  php_app___Aroot__app___Pm_Podels___Pt_Pag_T2ephp --> data_store__database_mysql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
