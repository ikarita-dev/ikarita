---
type: Part
title: "folder app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Laravel app `theatre`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/Actions/SellTicket.php`](../../../../app/Actions/SellTicket.php)

## What it does

No description yet.

## Entry points and pages

- REST `DELETE /tickets/{ticket}` · [PHP file `app/Http/Controllers/TicketController.php`](app/+h+ttp/+c+ontrollers/+t+icket+c+ontroller~2ephp.md) · [`app/Http/Controllers/TicketController.php:33`](../../../../app/Http/Controllers/TicketController.php#L33)
- REST `GET /` · [PHP file `app/Http/Controllers/ShowController.php`](app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:16`](../../../../app/Http/Controllers/ShowController.php#L16)
- REST `GET /about` · [PHP file `app/Http/Controllers/ShowController.php`](app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:62`](../../../../app/Http/Controllers/ShowController.php#L62)
- REST `GET /account` · [PHP file `app/Http/Controllers/AccountController.php`](app/+h+ttp/+c+ontrollers/+a+ccount+c+ontroller~2ephp.md) · [`app/Http/Controllers/AccountController.php:13`](../../../../app/Http/Controllers/AccountController.php#L13)
- REST `GET /account/export/{table}` · [PHP file `app/Http/Controllers/AccountController.php`](app/+h+ttp/+c+ontrollers/+a+ccount+c+ontroller~2ephp.md) · [`app/Http/Controllers/AccountController.php:20`](../../../../app/Http/Controllers/AccountController.php#L20)
- REST `GET /report` · [PHP file `app/Http/Controllers/ShowController.php`](app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:40`](../../../../app/Http/Controllers/ShowController.php#L40)
- REST `GET /report/seats` · [PHP file `app/Http/Controllers/ShowController.php`](app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:45`](../../../../app/Http/Controllers/ShowController.php#L45)
- REST `GET /report/with/{table}` · [PHP file `app/Http/Controllers/ShowController.php`](app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:55`](../../../../app/Http/Controllers/ShowController.php#L55)
- REST `GET /shows/{show}` · [PHP file `app/Http/Controllers/ShowController.php`](app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:26`](../../../../app/Http/Controllers/ShowController.php#L26)
- REST `GET /tickets/{ticket}` · [PHP file `app/Http/Controllers/TicketController.php`](app/+h+ttp/+c+ontrollers/+t+icket+c+ontroller~2ephp.md) · [`app/Http/Controllers/TicketController.php:24`](../../../../app/Http/Controllers/TicketController.php#L24)
- REST `POST /shows/{show}/tickets` · [PHP file `app/Http/Controllers/TicketController.php`](app/+h+ttp/+c+ontrollers/+t+icket+c+ontroller~2ephp.md) · [`app/Http/Controllers/TicketController.php:19`](../../../../app/Http/Controllers/TicketController.php#L19)
- REST `PUT /shows/{show}/tags` · [PHP file `app/Http/Controllers/ShowController.php`](app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:33`](../../../../app/Http/Controllers/ShowController.php#L33)
- Page `about.blade.php` · [PHP file `app/Http/Controllers/ShowController.php`](app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`resources/views/about.blade.php`](../../../../resources/views/about.blade.php)
- Page `account.blade.php` · [PHP file `app/Http/Controllers/AccountController.php`](app/+h+ttp/+c+ontrollers/+a+ccount+c+ontroller~2ephp.md) · [`resources/views/account.blade.php`](../../../../resources/views/account.blade.php)
- Page `shows/index.blade.php` · [PHP file `app/Http/Controllers/ShowController.php`](app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`resources/views/shows/index.blade.php`](../../../../resources/views/shows/index.blade.php)
- Page `shows/show.blade.php` · [PHP file `app/Http/Controllers/ShowController.php`](app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`resources/views/shows/show.blade.php`](../../../../resources/views/shows/show.blade.php)
- Page `tickets/show.blade.php` · [PHP file `app/Http/Controllers/TicketController.php`](app/+h+ttp/+c+ontrollers/+t+icket+c+ontroller~2ephp.md) · [`resources/views/tickets/show.blade.php`](../../../../resources/views/tickets/show.blade.php)

## Uses

- [MySQL database `MySQL`](../../data-store/database-mysql.md) · exact · 9 relations of parts inside · [`app/Http/Controllers/AccountController.php:6`](../../../../app/Http/Controllers/AccountController.php#L6)
- [templates `resources/views`](resources-views.md) · exact · 4 relations of parts inside · [`app/Http/Controllers/AccountController.php:17`](../../../../app/Http/Controllers/AccountController.php#L17)

## Used by

- [routes `routes`](routes.md) · exact · 3 relations of parts inside · [`routes/web.php:18`](../../../../routes/web.php#L18)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__app["folder app"]:::this
  php_app___Aroot__routes["routes routes"]
  php_app___Aroot__resources_views["templates resources/views"]
  php_app___Aroot__app --> data_store__database_mysql
  php_app___Aroot__app --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 3 related parts outside and 9 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  subgraph php_app___Aroot__app ["folder app"]
    php_app___Aroot__app__helpers_T2ephp["PHP file helpers.php"]
    php_app___Aroot__app___Pa_Pctions["folder Actions"]
    php_app___Aroot__app___Ph_Pttp["folder Http"]
    php_app___Aroot__app___Pm_Podels["Eloquent models Models"]
  end
  php_app___Aroot__app__helpers_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Pa_Pctions --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> data_store__database_mysql
  php_app___Aroot__app___Ph_Pttp -.-> php_app___Aroot__app__helpers_T2ephp
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pa_Pctions
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__resources_views
  php_app___Aroot__app___Pm_Podels --> data_store__database_mysql
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app/Http`](app/+h+ttp.md) · No description yet. · uses 5, used by 1

### Row 2

- [PHP file `app/helpers.php`](app/helpers~2ephp.md) · No description yet. · uses 1, used by 1
- [folder `app/Actions`](app/+a+ctions.md) · No description yet. · uses 1, used by 1
- [Eloquent models `app/Models`](app/+m+odels.md) · No description yet. · uses 1, used by 3
