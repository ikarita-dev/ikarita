---
type: Part
title: "PHP file app/Models/Record.php"
description: "What each thing of the theatre has: a history."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `theatre`](../../../@root.md) › [folder `app`](../../app.md) › [Eloquent models `app/Models`](../+m+odels.md) › PHP file `app/Models/Record.php`

# PHP file `app/Models/Record.php`

- Kind: PHP file
- Code: [`app/Models/Record.php`](../../../../../../app/Models/Record.php)

## What it does

> What each thing of the theatre has: a history.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../data-store/database-mysql.md) · exact · package `laravel/framework` · [`app/Models/Record.php:5`](../../../../../../app/Models/Record.php#L5)
- [PHP file `app/Models/LogEntry.php`](+l+og+e+ntry~2ephp.md) · exact · class `App\Models\LogEntry` · [`app/Models/Record.php:15`](../../../../../../app/Models/Record.php#L15)

## Used by

- [PHP file `app/Models/Show.php`](+s+how~2ephp.md) · exact · class `App\Models\Record` · [`app/Models/Show.php:13`](../../../../../../app/Models/Show.php#L13)
- [PHP file `app/Models/Ticket.php`](+t+icket~2ephp.md) · exact · class `App\Models\Record` · [`app/Models/Ticket.php:10`](../../../../../../app/Models/Ticket.php#L10)

Indirect: 3 more parts, through the parts above.

## Addresses to check

- `/`, `/report/with/{table}`, `/shows/{show}`, `/shows/{show}/tags`, `/shows/{show}/tickets`, `/tickets/{ticket}`

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__app___Pm_Podels___Pl_Pog_Pe_Pntry_T2ephp["PHP file LogEntry.php"]
  php_app___Aroot__app___Pm_Podels___Pr_Pecord_T2ephp["PHP file Record.php"]:::this
  php_app___Aroot__app___Pm_Podels___Ps_Phow_T2ephp["PHP file Show.php"]
  php_app___Aroot__app___Pm_Podels___Pt_Picket_T2ephp["PHP file Ticket.php"]
  php_app___Aroot__app___Pm_Podels___Pr_Pecord_T2ephp --> data_store__database_mysql
  php_app___Aroot__app___Pm_Podels___Pr_Pecord_T2ephp --> php_app___Aroot__app___Pm_Podels___Pl_Pog_Pe_Pntry_T2ephp
  php_app___Aroot__app___Pm_Podels___Ps_Phow_T2ephp --> php_app___Aroot__app___Pm_Podels___Pr_Pecord_T2ephp
  php_app___Aroot__app___Pm_Podels___Pt_Picket_T2ephp --> php_app___Aroot__app___Pm_Podels___Pr_Pecord_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
