---
type: Part
title: "PHP file app/Actions/SellTicket.php"
description: "Sells one seat of a show to one person."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `theatre`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/Actions`](../+a+ctions.md) › PHP file `app/Actions/SellTicket.php`

# PHP file `app/Actions/SellTicket.php`

- Kind: PHP file
- Code: [`app/Actions/SellTicket.php`](../../../../../../app/Actions/SellTicket.php)

## What it does

> Sells one seat of a show to one person.

## Entry points and pages

None.

## Uses

- [Eloquent models `app/Models`](../+m+odels.md) · exact · 3 relations of parts inside · [`app/Actions/SellTicket.php:5`](../../../../../../app/Actions/SellTicket.php#L5)

## Used by

- [folder `app/Http`](../+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/TicketController.php:5`](../../../../../../app/Http/Controllers/TicketController.php#L5)

## Addresses to check

- `/shows/{show}/tickets`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pa_Pctions___Ps_Pell_Pt_Picket_T2ephp["PHP file SellTicket.php"]:::this
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__app___Pa_Pctions___Ps_Pell_Pt_Picket_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pa_Pctions___Ps_Pell_Pt_Picket_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
