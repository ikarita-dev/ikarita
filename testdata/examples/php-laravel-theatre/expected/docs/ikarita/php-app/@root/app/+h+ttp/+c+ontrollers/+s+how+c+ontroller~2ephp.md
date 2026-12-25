---
type: Part
title: "PHP file app/Http/Controllers/ShowController.php"
description: "Shows the programme of the theatre."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `theatre`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Http`](../../+h+ttp.md) › [Laravel controllers `app/Http/Controllers`](../+c+ontrollers.md) › PHP file `app/Http/Controllers/ShowController.php`

# PHP file `app/Http/Controllers/ShowController.php`

- Kind: PHP file
- Code: [`app/Http/Controllers/ShowController.php`](../../../../../../../app/Http/Controllers/ShowController.php)
- Base class: `Controller`

## What it does

> Shows the programme of the theatre.

## Entry points and pages

- REST `GET /` · [`app/Http/Controllers/ShowController.php:16`](../../../../../../../app/Http/Controllers/ShowController.php#L16)
- REST `GET /about` · [`app/Http/Controllers/ShowController.php:62`](../../../../../../../app/Http/Controllers/ShowController.php#L62)
- REST `GET /report` · [`app/Http/Controllers/ShowController.php:40`](../../../../../../../app/Http/Controllers/ShowController.php#L40)
- REST `GET /report/seats` · [`app/Http/Controllers/ShowController.php:45`](../../../../../../../app/Http/Controllers/ShowController.php#L45)
- REST `GET /report/with/{table}` · [`app/Http/Controllers/ShowController.php:55`](../../../../../../../app/Http/Controllers/ShowController.php#L55)
- REST `GET /shows/{show}` · [`app/Http/Controllers/ShowController.php:26`](../../../../../../../app/Http/Controllers/ShowController.php#L26)
- REST `PUT /shows/{show}/tags` · [`app/Http/Controllers/ShowController.php:33`](../../../../../../../app/Http/Controllers/ShowController.php#L33)
- Page `about.blade.php` · [`resources/views/about.blade.php`](../../../../../../../resources/views/about.blade.php)
- Page `shows/index.blade.php` · [`resources/views/shows/index.blade.php`](../../../../../../../resources/views/shows/index.blade.php)
- Page `shows/show.blade.php` · [`resources/views/shows/show.blade.php`](../../../../../../../resources/views/shows/show.blade.php)

## Uses

- [MySQL database `MySQL`](../../../../../data-store/database-mysql.md) · exact · package `laravel/framework` · [`app/Http/Controllers/ShowController.php:9`](../../../../../../../app/Http/Controllers/ShowController.php#L9)
- [PHP file `app/helpers.php`](../../helpers~2ephp.md) · approximate · `function setting` · [`app/Http/Controllers/ShowController.php:23`](../../../../../../../app/Http/Controllers/ShowController.php#L23)
- [Eloquent models `app/Models`](../../+m+odels.md) · exact · 2 relations of parts inside · [`app/Http/Controllers/ShowController.php:5`](../../../../../../../app/Http/Controllers/ShowController.php#L5)
- [templates `resources/views`](../../../resources-views.md) · exact · shows `about.blade.php`, and 1 relation of a part inside · [`app/Http/Controllers/ShowController.php:64`](../../../../../../../app/Http/Controllers/ShowController.php#L64)

## Used by

- [routes `routes`](../../../routes.md) · exact · runs `GET /` · [`routes/web.php:8`](../../../../../../../routes/web.php#L8)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ps_Phow_Pc_Pontroller_T2ephp["PHP file ShowController.php"]:::this
  php_app___Aroot__app__helpers_T2ephp["PHP file helpers.php"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ps_Phow_Pc_Pontroller_T2ephp --> data_store__database_mysql
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ps_Phow_Pc_Pontroller_T2ephp -.-> php_app___Aroot__app__helpers_T2ephp
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ps_Phow_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ps_Phow_Pc_Pontroller_T2ephp --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ps_Phow_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
