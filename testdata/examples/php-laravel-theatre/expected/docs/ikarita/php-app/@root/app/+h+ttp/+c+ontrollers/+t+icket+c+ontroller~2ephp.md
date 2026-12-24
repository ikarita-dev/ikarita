---
type: Part
title: "PHP file app/Http/Controllers/TicketController.php"
description: "Sells a ticket and takes it back."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `theatre`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Http`](../../+h+ttp.md) › [Laravel controllers `app/Http/Controllers`](../+c+ontrollers.md) › PHP file `app/Http/Controllers/TicketController.php`

# PHP file `app/Http/Controllers/TicketController.php`

- Kind: PHP file
- Code: [`app/Http/Controllers/TicketController.php`](../../../../../../../app/Http/Controllers/TicketController.php)
- Base class: `Controller`

## What it does

> Sells a ticket and takes it back.

## Entry points and pages

- REST `DELETE /tickets/{ticket}` · [`app/Http/Controllers/TicketController.php:33`](../../../../../../../app/Http/Controllers/TicketController.php#L33)
- REST `GET /tickets/{ticket}` · [`app/Http/Controllers/TicketController.php:24`](../../../../../../../app/Http/Controllers/TicketController.php#L24)
- REST `POST /shows/{show}/tickets` · [`app/Http/Controllers/TicketController.php:19`](../../../../../../../app/Http/Controllers/TicketController.php#L19)
- Page `tickets/show.blade.php` · [`resources/views/tickets/show.blade.php`](../../../../../../../resources/views/tickets/show.blade.php)

## Uses

- [folder `app/Actions`](../../+a+ctions.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/TicketController.php:5`](../../../../../../../app/Http/Controllers/TicketController.php#L5)
- [Eloquent models `app/Models`](../../+m+odels.md) · exact · 2 relations of parts inside · [`app/Http/Controllers/TicketController.php:6`](../../../../../../../app/Http/Controllers/TicketController.php#L6)
- [templates `resources/views`](../../../resources-views.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/TicketController.php:30`](../../../../../../../app/Http/Controllers/TicketController.php#L30)

## Used by

- [routes `routes`](../../../routes.md) · exact · runs `POST /shows/{show}/tickets` · [`routes/web.php:13`](../../../../../../../routes/web.php#L13)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pt_Picket_Pc_Pontroller_T2ephp["PHP file TicketController.php"]:::this
  php_app___Aroot__app___Pa_Pctions["folder Actions"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pt_Picket_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pa_Pctions
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pt_Picket_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pt_Picket_Pc_Pontroller_T2ephp --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pt_Picket_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
