---
type: Part
title: "PHP file app/Models/Show.php"
description: "One show of the programme."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `theatre`](../../../@root.md) › [folder `app`](../../app.md) › [Eloquent models `app/Models`](../+m+odels.md) › PHP file `app/Models/Show.php`

# PHP file `app/Models/Show.php`

- Kind: PHP file
- Code: [`app/Models/Show.php`](../../../../../../app/Models/Show.php)

## What it does

> One show of the programme.

## Entry points and pages

None.

## Uses

- [PHP file `app/Models/Record.php`](+r+ecord~2ephp.md) · exact · class `App\Models\Record` · [`app/Models/Show.php:13`](../../../../../../app/Models/Show.php#L13)
- [PHP file `app/Models/Seat.php`](+s+eat~2ephp.md) · exact · class `App\Models\Seat` · [`app/Models/Show.php:17`](../../../../../../app/Models/Show.php#L17)
- [PHP file `app/Models/Stage.php`](+s+tage~2ephp.md) · exact · class `App\Models\Stage` · [`app/Models/Show.php:22`](../../../../../../app/Models/Show.php#L22)
- [PHP file `app/Models/Tag.php`](+t+ag~2ephp.md) · exact · class `App\Models\Tag` · [`app/Models/Show.php:27`](../../../../../../app/Models/Show.php#L27)

Indirect: 2 more parts, through the parts above.

## Used by

- [PHP file `app/Models/Ticket.php`](+t+icket~2ephp.md) · exact · class `App\Models\Show` · [`app/Models/Ticket.php:14`](../../../../../../app/Models/Ticket.php#L14)
- [folder `app/Actions`](../+a+ctions.md) · exact · 1 relation of a part inside · [`app/Actions/SellTicket.php:5`](../../../../../../app/Actions/SellTicket.php#L5)
- [folder `app/Http`](../+h+ttp.md) · exact · 2 relations of parts inside · [`app/Http/Controllers/ShowController.php:6`](../../../../../../app/Http/Controllers/ShowController.php#L6)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `/`, `/report/with/{table}`, `/shows/{show}`, `/shows/{show}/tags`, `/shows/{show}/tickets`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pm_Podels___Pr_Pecord_T2ephp["PHP file Record.php"]
  php_app___Aroot__app___Pm_Podels___Ps_Peat_T2ephp["PHP file Seat.php"]
  php_app___Aroot__app___Pm_Podels___Ps_Phow_T2ephp["PHP file Show.php"]:::this
  php_app___Aroot__app___Pm_Podels___Ps_Ptage_T2ephp["PHP file Stage.php"]
  php_app___Aroot__app___Pm_Podels___Pt_Pag_T2ephp["PHP file Tag.php"]
  php_app___Aroot__app___Pm_Podels___Pt_Picket_T2ephp["PHP file Ticket.php"]
  php_app___Aroot__app___Pa_Pctions["folder Actions"]:::outside
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Podels___Ps_Phow_T2ephp --> php_app___Aroot__app___Pm_Podels___Pr_Pecord_T2ephp
  php_app___Aroot__app___Pm_Podels___Ps_Phow_T2ephp --> php_app___Aroot__app___Pm_Podels___Ps_Peat_T2ephp
  php_app___Aroot__app___Pm_Podels___Ps_Phow_T2ephp --> php_app___Aroot__app___Pm_Podels___Ps_Ptage_T2ephp
  php_app___Aroot__app___Pm_Podels___Ps_Phow_T2ephp --> php_app___Aroot__app___Pm_Podels___Pt_Pag_T2ephp
  php_app___Aroot__app___Pm_Podels___Pt_Picket_T2ephp --> php_app___Aroot__app___Pm_Podels___Ps_Phow_T2ephp
  php_app___Aroot__app___Pa_Pctions --> php_app___Aroot__app___Pm_Podels___Ps_Phow_T2ephp
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels___Ps_Phow_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
