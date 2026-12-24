---
type: Part
title: "PHP file app/Models/User.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `theatre`](../../../@root.md) › [folder `app`](../../app.md) › [Eloquent models `app/Models`](../+m+odels.md) › PHP file `app/Models/User.php`

# PHP file `app/Models/User.php`

- Kind: PHP file
- Code: [`app/Models/User.php`](../../../../../../app/Models/User.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../data-store/database-mysql.md) · exact · package `laravel/framework` · [`app/Models/User.php:6`](../../../../../../app/Models/User.php#L6)
- [PHP file `app/Models/Ticket.php`](+t+icket~2ephp.md) · exact · class `App\Models\Ticket` · [`app/Models/User.php:12`](../../../../../../app/Models/User.php#L12)

Indirect: 6 more parts, through the parts above.

## Used by

- [folder `app/Actions`](../+a+ctions.md) · exact · 1 relation of a part inside · [`app/Actions/SellTicket.php:7`](../../../../../../app/Actions/SellTicket.php#L7)

## Addresses to check

- `/account`, `/shows/{show}/tickets`

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__app___Pm_Podels___Pt_Picket_T2ephp["PHP file Ticket.php"]
  php_app___Aroot__app___Pm_Podels___Pu_Pser_T2ephp["PHP file User.php"]:::this
  php_app___Aroot__app___Pa_Pctions["folder Actions"]:::outside
  php_app___Aroot__app___Pm_Podels___Pu_Pser_T2ephp --> data_store__database_mysql
  php_app___Aroot__app___Pm_Podels___Pu_Pser_T2ephp --> php_app___Aroot__app___Pm_Podels___Pt_Picket_T2ephp
  php_app___Aroot__app___Pa_Pctions --> php_app___Aroot__app___Pm_Podels___Pu_Pser_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
