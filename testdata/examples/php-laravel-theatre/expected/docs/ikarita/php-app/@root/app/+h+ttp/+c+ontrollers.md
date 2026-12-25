---
type: Part
title: "Laravel controllers app/Http/Controllers"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `theatre`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/Http`](../+h+ttp.md) › Laravel controllers `app/Http/Controllers`

# Laravel controllers `app/Http/Controllers`

- Kind: Laravel controllers
- Code: [`app/Http/Controllers/AccountController.php`](../../../../../../app/Http/Controllers/AccountController.php)

## What it does

No description yet.

## Entry points and pages

- REST `DELETE /tickets/{ticket}` · [PHP file `app/Http/Controllers/TicketController.php`](+c+ontrollers/+t+icket+c+ontroller~2ephp.md) · [`app/Http/Controllers/TicketController.php:33`](../../../../../../app/Http/Controllers/TicketController.php#L33)
- REST `GET /` · [PHP file `app/Http/Controllers/ShowController.php`](+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:16`](../../../../../../app/Http/Controllers/ShowController.php#L16)
- REST `GET /about` · [PHP file `app/Http/Controllers/ShowController.php`](+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:62`](../../../../../../app/Http/Controllers/ShowController.php#L62)
- REST `GET /account` · [PHP file `app/Http/Controllers/AccountController.php`](+c+ontrollers/+a+ccount+c+ontroller~2ephp.md) · [`app/Http/Controllers/AccountController.php:13`](../../../../../../app/Http/Controllers/AccountController.php#L13)
- REST `GET /account/export/{table}` · [PHP file `app/Http/Controllers/AccountController.php`](+c+ontrollers/+a+ccount+c+ontroller~2ephp.md) · [`app/Http/Controllers/AccountController.php:20`](../../../../../../app/Http/Controllers/AccountController.php#L20)
- REST `GET /report` · [PHP file `app/Http/Controllers/ShowController.php`](+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:40`](../../../../../../app/Http/Controllers/ShowController.php#L40)
- REST `GET /report/seats` · [PHP file `app/Http/Controllers/ShowController.php`](+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:45`](../../../../../../app/Http/Controllers/ShowController.php#L45)
- REST `GET /report/with/{table}` · [PHP file `app/Http/Controllers/ShowController.php`](+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:55`](../../../../../../app/Http/Controllers/ShowController.php#L55)
- REST `GET /shows/{show}` · [PHP file `app/Http/Controllers/ShowController.php`](+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:26`](../../../../../../app/Http/Controllers/ShowController.php#L26)
- REST `GET /tickets/{ticket}` · [PHP file `app/Http/Controllers/TicketController.php`](+c+ontrollers/+t+icket+c+ontroller~2ephp.md) · [`app/Http/Controllers/TicketController.php:24`](../../../../../../app/Http/Controllers/TicketController.php#L24)
- REST `POST /shows/{show}/tickets` · [PHP file `app/Http/Controllers/TicketController.php`](+c+ontrollers/+t+icket+c+ontroller~2ephp.md) · [`app/Http/Controllers/TicketController.php:19`](../../../../../../app/Http/Controllers/TicketController.php#L19)
- REST `PUT /shows/{show}/tags` · [PHP file `app/Http/Controllers/ShowController.php`](+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:33`](../../../../../../app/Http/Controllers/ShowController.php#L33)
- Page `about.blade.php` · [PHP file `app/Http/Controllers/ShowController.php`](+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`resources/views/about.blade.php`](../../../../../../resources/views/about.blade.php)
- Page `account.blade.php` · [PHP file `app/Http/Controllers/AccountController.php`](+c+ontrollers/+a+ccount+c+ontroller~2ephp.md) · [`resources/views/account.blade.php`](../../../../../../resources/views/account.blade.php)
- Page `shows/index.blade.php` · [PHP file `app/Http/Controllers/ShowController.php`](+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`resources/views/shows/index.blade.php`](../../../../../../resources/views/shows/index.blade.php)
- Page `shows/show.blade.php` · [PHP file `app/Http/Controllers/ShowController.php`](+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`resources/views/shows/show.blade.php`](../../../../../../resources/views/shows/show.blade.php)
- Page `tickets/show.blade.php` · [PHP file `app/Http/Controllers/TicketController.php`](+c+ontrollers/+t+icket+c+ontroller~2ephp.md) · [`resources/views/tickets/show.blade.php`](../../../../../../resources/views/tickets/show.blade.php)

## Uses

- [MySQL database `MySQL`](../../../../data-store/database-mysql.md) · exact · 2 relations of parts inside · [`app/Http/Controllers/AccountController.php:6`](../../../../../../app/Http/Controllers/AccountController.php#L6)
- [PHP file `app/helpers.php`](../helpers~2ephp.md) · approximate · 1 relation of a part inside · [`app/Http/Controllers/ShowController.php:23`](../../../../../../app/Http/Controllers/ShowController.php#L23)
- [folder `app/Actions`](../+a+ctions.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/TicketController.php:5`](../../../../../../app/Http/Controllers/TicketController.php#L5)
- [Eloquent models `app/Models`](../+m+odels.md) · exact · 4 relations of parts inside · [`app/Http/Controllers/ShowController.php:5`](../../../../../../app/Http/Controllers/ShowController.php#L5)
- [templates `resources/views`](../../resources-views.md) · exact · 4 relations of parts inside · [`app/Http/Controllers/AccountController.php:17`](../../../../../../app/Http/Controllers/AccountController.php#L17)

## Used by

- [routes `routes`](../../routes.md) · exact · 3 relations of parts inside · [`routes/web.php:18`](../../../../../../routes/web.php#L18)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__app__helpers_T2ephp["PHP file helpers.php"]:::outside
  php_app___Aroot__app___Pa_Pctions["folder Actions"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers["Laravel controllers Controllers"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> data_store__database_mysql
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers -.-> php_app___Aroot__app__helpers_T2ephp
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__app___Pa_Pctions
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 6 related parts outside and 12 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__app__helpers_T2ephp["PHP file helpers.php"]:::outside
  php_app___Aroot__app___Pa_Pctions["folder Actions"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  subgraph php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers ["Laravel controllers Controllers"]
    php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pccount_Pc_Pontroller_T2ephp["PHP file AccountController.php"]
    php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pc_Pontroller_T2ephp["PHP file Controller.php"]
    php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ps_Phow_Pc_Pontroller_T2ephp["PHP file ShowController.php"]
    php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pt_Picket_Pc_Pontroller_T2ephp["PHP file TicketController.php"]
  end
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pccount_Pc_Pontroller_T2ephp --> data_store__database_mysql
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pccount_Pc_Pontroller_T2ephp --> php_app___Aroot__resources_views
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ps_Phow_Pc_Pontroller_T2ephp --> data_store__database_mysql
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ps_Phow_Pc_Pontroller_T2ephp -.-> php_app___Aroot__app__helpers_T2ephp
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ps_Phow_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ps_Phow_Pc_Pontroller_T2ephp --> php_app___Aroot__resources_views
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pt_Picket_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pa_Pctions
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pt_Picket_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pt_Picket_Pc_Pontroller_T2ephp --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pccount_Pc_Pontroller_T2ephp
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ps_Phow_Pc_Pontroller_T2ephp
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pt_Picket_Pc_Pontroller_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Http/Controllers/AccountController.php`](+c+ontrollers/+a+ccount+c+ontroller~2ephp.md) · Shows a person their tickets. · uses 2, used by 1
- [PHP file `app/Http/Controllers/Controller.php`](+c+ontrollers/+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 0
- [PHP file `app/Http/Controllers/ShowController.php`](+c+ontrollers/+s+how+c+ontroller~2ephp.md) · Shows the programme of the theatre. · uses 4, used by 1
- [PHP file `app/Http/Controllers/TicketController.php`](+c+ontrollers/+t+icket+c+ontroller~2ephp.md) · Sells a ticket and takes it back. · uses 3, used by 1
