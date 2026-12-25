---
type: Part
title: "Laravel app theatre"
description: "A theatre: its shows, its seats and its tickets."
x-ikarita-format: "1"
---

[Map](../README.md) › Laravel app `theatre`

# Laravel app `theatre`

- Kind: Laravel app
- Output: website
- Code: [`composer.json`](../../../composer.json)
- Tags: `laravel/framework`

## What it does

The `description` in `composer.json`: A theatre: its shows, its seats and its tickets.

Not on the map: 2 configuration files.

## Entry points and pages

- REST `DELETE /tickets/{ticket}` · [PHP file `app/Http/Controllers/TicketController.php`](@root/app/+h+ttp/+c+ontrollers/+t+icket+c+ontroller~2ephp.md) · [`app/Http/Controllers/TicketController.php:33`](../../../app/Http/Controllers/TicketController.php#L33)
- REST `GET /` · [PHP file `app/Http/Controllers/ShowController.php`](@root/app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:16`](../../../app/Http/Controllers/ShowController.php#L16)
- REST `GET /about` · [PHP file `app/Http/Controllers/ShowController.php`](@root/app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:62`](../../../app/Http/Controllers/ShowController.php#L62)
- REST `GET /account` · [PHP file `app/Http/Controllers/AccountController.php`](@root/app/+h+ttp/+c+ontrollers/+a+ccount+c+ontroller~2ephp.md) · [`app/Http/Controllers/AccountController.php:13`](../../../app/Http/Controllers/AccountController.php#L13)
- REST `GET /account/export/{table}` · [PHP file `app/Http/Controllers/AccountController.php`](@root/app/+h+ttp/+c+ontrollers/+a+ccount+c+ontroller~2ephp.md) · [`app/Http/Controllers/AccountController.php:20`](../../../app/Http/Controllers/AccountController.php#L20)
- REST `GET /report` · [PHP file `app/Http/Controllers/ShowController.php`](@root/app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:40`](../../../app/Http/Controllers/ShowController.php#L40)
- REST `GET /report/seats` · [PHP file `app/Http/Controllers/ShowController.php`](@root/app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:45`](../../../app/Http/Controllers/ShowController.php#L45)
- REST `GET /report/with/{table}` · [PHP file `app/Http/Controllers/ShowController.php`](@root/app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:55`](../../../app/Http/Controllers/ShowController.php#L55)
- REST `GET /shows/{show}` · [PHP file `app/Http/Controllers/ShowController.php`](@root/app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:26`](../../../app/Http/Controllers/ShowController.php#L26)
- REST `GET /tickets/{ticket}` · [PHP file `app/Http/Controllers/TicketController.php`](@root/app/+h+ttp/+c+ontrollers/+t+icket+c+ontroller~2ephp.md) · [`app/Http/Controllers/TicketController.php:24`](../../../app/Http/Controllers/TicketController.php#L24)
- REST `POST /shows/{show}/tickets` · [PHP file `app/Http/Controllers/TicketController.php`](@root/app/+h+ttp/+c+ontrollers/+t+icket+c+ontroller~2ephp.md) · [`app/Http/Controllers/TicketController.php:19`](../../../app/Http/Controllers/TicketController.php#L19)
- REST `PUT /shows/{show}/tags` · [PHP file `app/Http/Controllers/ShowController.php`](@root/app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`app/Http/Controllers/ShowController.php:33`](../../../app/Http/Controllers/ShowController.php#L33)
- Page `about.blade.php` · [PHP file `app/Http/Controllers/ShowController.php`](@root/app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`resources/views/about.blade.php`](../../../resources/views/about.blade.php)
- Page `account.blade.php` · [PHP file `app/Http/Controllers/AccountController.php`](@root/app/+h+ttp/+c+ontrollers/+a+ccount+c+ontroller~2ephp.md) · [`resources/views/account.blade.php`](../../../resources/views/account.blade.php)
- Page `shows/index.blade.php` · [PHP file `app/Http/Controllers/ShowController.php`](@root/app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`resources/views/shows/index.blade.php`](../../../resources/views/shows/index.blade.php)
- Page `shows/show.blade.php` · [PHP file `app/Http/Controllers/ShowController.php`](@root/app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md) · [`resources/views/shows/show.blade.php`](../../../resources/views/shows/show.blade.php)
- Page `tickets/show.blade.php` · [PHP file `app/Http/Controllers/TicketController.php`](@root/app/+h+ttp/+c+ontrollers/+t+icket+c+ontroller~2ephp.md) · [`resources/views/tickets/show.blade.php`](../../../resources/views/tickets/show.blade.php)

## Uses

- [MySQL database `MySQL`](../data-store/database-mysql.md) · exact · 9 relations of parts inside · [`app/Http/Controllers/AccountController.php:6`](../../../app/Http/Controllers/AccountController.php#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]
  php_app___Aroot("Laravel app theatre · website"):::this
  php_app___Aroot --> data_store__database_mysql
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 1 related part outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  subgraph php_app___Aroot ["Laravel app theatre · website"]
    php_app___Aroot__config["settings config"]
    php_app___Aroot__app["folder app"]
    php_app___Aroot__routes["routes routes"]
    php_app___Aroot__resources_views["templates resources/views"]
  end
  php_app___Aroot__app --> data_store__database_mysql
  php_app___Aroot__app --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `1 .php`. · uses 0, used by 0
- [routes `routes`](@root/routes.md) · Routes. · uses 1, used by 0

### Row 2

- [folder `app`](@root/app.md) · No description yet. · uses 2, used by 1
- [templates `resources/views`](@root/resources-views.md) · Templates: files `2 .php`. · uses 0, used by 1
