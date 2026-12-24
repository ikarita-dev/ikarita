---
type: Part
title: "PHP file app/Http/Controllers/AccountController.php"
description: "Shows a person their tickets."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `theatre`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Http`](../../+h+ttp.md) › [Laravel controllers `app/Http/Controllers`](../+c+ontrollers.md) › PHP file `app/Http/Controllers/AccountController.php`

# PHP file `app/Http/Controllers/AccountController.php`

- Kind: PHP file
- Code: [`app/Http/Controllers/AccountController.php`](../../../../../../../app/Http/Controllers/AccountController.php)
- Base class: `Controller`

## What it does

> Shows a person their tickets.

## Entry points and pages

- REST `GET /account` · [`app/Http/Controllers/AccountController.php:13`](../../../../../../../app/Http/Controllers/AccountController.php#L13)
- REST `GET /account/export/{table}` · [`app/Http/Controllers/AccountController.php:20`](../../../../../../../app/Http/Controllers/AccountController.php#L20)
- Page `account.blade.php` · [`resources/views/account.blade.php`](../../../../../../../resources/views/account.blade.php)

## Uses

- [MySQL database `MySQL`](../../../../../data-store/database-mysql.md) · exact · package `laravel/framework` · [`app/Http/Controllers/AccountController.php:6`](../../../../../../../app/Http/Controllers/AccountController.php#L6)
- [templates `resources/views`](../../../resources-views.md) · exact · shows `account.blade.php` · [`app/Http/Controllers/AccountController.php:17`](../../../../../../../app/Http/Controllers/AccountController.php#L17)

## Used by

- [routes `routes`](../../../routes.md) · exact · runs `GET /account` · [`routes/web.php:16`](../../../../../../../routes/web.php#L16)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pccount_Pc_Pontroller_T2ephp["PHP file AccountController.php"]:::this
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pccount_Pc_Pontroller_T2ephp --> data_store__database_mysql
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pccount_Pc_Pontroller_T2ephp --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pccount_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
