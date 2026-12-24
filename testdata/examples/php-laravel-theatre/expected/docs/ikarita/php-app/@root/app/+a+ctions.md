---
type: Part
title: "folder app/Actions"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `theatre`](../../@root.md) › [folder `app`](../app.md) › folder `app/Actions`

# folder `app/Actions`

- Kind: folder
- Code: [`app/Actions/SellTicket.php`](../../../../../app/Actions/SellTicket.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Eloquent models `app/Models`](+m+odels.md) · exact · 3 relations of parts inside · [`app/Actions/SellTicket.php:5`](../../../../../app/Actions/SellTicket.php#L5)

Indirect: 1 more part, through the parts above.

## Used by

- [folder `app/Http`](+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/TicketController.php:5`](../../../../../app/Http/Controllers/TicketController.php#L5)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pa_Pctions["folder Actions"]:::this
  php_app___Aroot__app___Ph_Pttp["folder Http"]
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]
  php_app___Aroot__app___Pa_Pctions --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pa_Pctions
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  subgraph php_app___Aroot__app___Pa_Pctions ["folder Actions"]
    php_app___Aroot__app___Pa_Pctions___Ps_Pell_Pt_Picket_T2ephp["PHP file SellTicket.php"]
  end
  php_app___Aroot__app___Pa_Pctions___Ps_Pell_Pt_Picket_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pa_Pctions___Ps_Pell_Pt_Picket_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Actions/SellTicket.php`](+a+ctions/+s+ell+t+icket~2ephp.md) · Sells one seat of a show to one person. · uses 1, used by 1
