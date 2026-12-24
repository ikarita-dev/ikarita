---
type: Part
title: "PHP file app/Models/LogEntry.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `theatre`](../../../@root.md) › [folder `app`](../../app.md) › [Eloquent models `app/Models`](../+m+odels.md) › PHP file `app/Models/LogEntry.php`

# PHP file `app/Models/LogEntry.php`

- Kind: PHP file
- Code: [`app/Models/LogEntry.php`](../../../../../../app/Models/LogEntry.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../data-store/database-mysql.md) · exact · package `laravel/framework` · [`app/Models/LogEntry.php:5`](../../../../../../app/Models/LogEntry.php#L5)

## Used by

- [PHP file `app/Models/Record.php`](+r+ecord~2ephp.md) · exact · class `App\Models\LogEntry` · [`app/Models/Record.php:15`](../../../../../../app/Models/Record.php#L15)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__app___Pm_Podels___Pl_Pog_Pe_Pntry_T2ephp["PHP file LogEntry.php"]:::this
  php_app___Aroot__app___Pm_Podels___Pr_Pecord_T2ephp["PHP file Record.php"]
  php_app___Aroot__app___Pm_Podels___Pl_Pog_Pe_Pntry_T2ephp --> data_store__database_mysql
  php_app___Aroot__app___Pm_Podels___Pr_Pecord_T2ephp --> php_app___Aroot__app___Pm_Podels___Pl_Pog_Pe_Pntry_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
