---
type: Part
title: "PHP file app/Models/Ticket.php"
description: "One seat that a person paid for."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `theatre`](../../../@root.md) › [folder `app`](../../app.md) › [Eloquent models `app/Models`](../+m+odels.md) › PHP file `app/Models/Ticket.php`

# PHP file `app/Models/Ticket.php`

- Kind: PHP file
- Code: [`app/Models/Ticket.php`](../../../../../../app/Models/Ticket.php)

## What it does

> One seat that a person paid for.

## Entry points and pages

None.

## Uses

- [PHP file `app/Models/Record.php`](+r+ecord~2ephp.md) · exact · class `App\Models\Record` · [`app/Models/Ticket.php:10`](../../../../../../app/Models/Ticket.php#L10)
- [PHP file `app/Models/Show.php`](+s+how~2ephp.md) · exact · class `App\Models\Show` · [`app/Models/Ticket.php:14`](../../../../../../app/Models/Ticket.php#L14)

Indirect: 5 more parts, through the parts above.

## Used by

- [PHP file `app/Models/User.php`](+u+ser~2ephp.md) · exact · class `App\Models\Ticket` · [`app/Models/User.php:12`](../../../../../../app/Models/User.php#L12)
- [folder `app/Actions`](../+a+ctions.md) · exact · 1 relation of a part inside · [`app/Actions/SellTicket.php:6`](../../../../../../app/Actions/SellTicket.php#L6)
- [folder `app/Http`](../+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/TicketController.php:7`](../../../../../../app/Http/Controllers/TicketController.php#L7)

## Addresses to check

- `/shows/{show}/tickets`, `/tickets/{ticket}`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pm_Podels___Pr_Pecord_T2ephp["PHP file Record.php"]
  php_app___Aroot__app___Pm_Podels___Ps_Phow_T2ephp["PHP file Show.php"]
  php_app___Aroot__app___Pm_Podels___Pt_Picket_T2ephp["PHP file Ticket.php"]:::this
  php_app___Aroot__app___Pm_Podels___Pu_Pser_T2ephp["PHP file User.php"]
  php_app___Aroot__app___Pa_Pctions["folder Actions"]:::outside
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Podels___Pt_Picket_T2ephp --> php_app___Aroot__app___Pm_Podels___Pr_Pecord_T2ephp
  php_app___Aroot__app___Pm_Podels___Pt_Picket_T2ephp --> php_app___Aroot__app___Pm_Podels___Ps_Phow_T2ephp
  php_app___Aroot__app___Pm_Podels___Pu_Pser_T2ephp --> php_app___Aroot__app___Pm_Podels___Pt_Picket_T2ephp
  php_app___Aroot__app___Pa_Pctions --> php_app___Aroot__app___Pm_Podels___Pt_Picket_T2ephp
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels___Pt_Picket_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
