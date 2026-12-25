---
type: Part
title: "Eloquent models app/Models"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `theatre`](../../@root.md) › [folder `app`](../app.md) › Eloquent models `app/Models`

# Eloquent models `app/Models`

- Kind: Eloquent models
- Code: [`app/Models/LogEntry.php`](../../../../../app/Models/LogEntry.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../data-store/database-mysql.md) · exact · 7 relations of parts inside · [`app/Models/LogEntry.php:5`](../../../../../app/Models/LogEntry.php#L5)

## Used by

- [PHP file `app/helpers.php`](helpers~2ephp.md) · exact · 1 relation of a part inside · [`app/helpers.php:3`](../../../../../app/helpers.php#L3)
- [folder `app/Actions`](+a+ctions.md) · exact · 3 relations of parts inside · [`app/Actions/SellTicket.php:5`](../../../../../app/Actions/SellTicket.php#L5)
- [folder `app/Http`](+h+ttp.md) · exact · 4 relations of parts inside · [`app/Http/Controllers/ShowController.php:5`](../../../../../app/Http/Controllers/ShowController.php#L5)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__app__helpers_T2ephp["PHP file helpers.php"]
  php_app___Aroot__app___Pa_Pctions["folder Actions"]
  php_app___Aroot__app___Ph_Pttp["folder Http"]
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::this
  php_app___Aroot__app__helpers_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Pa_Pctions --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Pm_Podels --> data_store__database_mysql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 9 parts inside, 4 related parts outside and 23 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Models/Setting.php`](+m+odels/+s+etting~2ephp.md) · No description yet. · uses 1, used by 1
- [PHP file `app/Models/User.php`](+m+odels/+u+ser~2ephp.md) · No description yet. · uses 2, used by 1

### Row 2

- [PHP file `app/Models/Show.php`](+m+odels/+s+how~2ephp.md) · One show of the programme. · uses 4, used by 3
- [PHP file `app/Models/Ticket.php`](+m+odels/+t+icket~2ephp.md) · One seat that a person paid for. · uses 2, used by 3

### Row 3

- [PHP file `app/Models/LogEntry.php`](+m+odels/+l+og+e+ntry~2ephp.md) · No description yet. · uses 1, used by 1
- [PHP file `app/Models/Record.php`](+m+odels/+r+ecord~2ephp.md) · What each thing of the theatre has: a history. · uses 2, used by 2
- [PHP file `app/Models/Seat.php`](+m+odels/+s+eat~2ephp.md) · No description yet. · uses 2, used by 2
- [PHP file `app/Models/Stage.php`](+m+odels/+s+tage~2ephp.md) · No description yet. · uses 1, used by 2
- [PHP file `app/Models/Tag.php`](+m+odels/+t+ag~2ephp.md) · No description yet. · uses 1, used by 1
