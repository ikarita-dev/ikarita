---
type: Part
title: "CakePHP controllers src/Controller"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `garden`](../../@root.md) › [folder `src`](../src.md) › CakePHP controllers `src/Controller`

# CakePHP controllers `src/Controller`

- Kind: CakePHP controllers
- Code: [`src/Controller/Admin/DashboardController.php`](../../../../../src/Controller/Admin/DashboardController.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /` · [PHP file `src/Controller/PagesController.php`](+c+ontroller/+p+ages+c+ontroller~2ephp.md) · [`src/Controller/PagesController.php:8`](../../../../../src/Controller/PagesController.php#L8)
- REST `ANY /api/…/beds` · [PHP file `src/Controller/Api/HarvestsController.php`](+c+ontroller/+a+pi/+h+arvests+c+ontroller~2ephp.md) · [`src/Controller/Api/HarvestsController.php:10`](../../../../../src/Controller/Api/HarvestsController.php#L10)
- REST `ANY /garden-beds` · [PHP file `src/Controller/GardenBedsController.php`](+c+ontroller/+g+arden+b+eds+c+ontroller~2ephp.md) · [`src/Controller/GardenBedsController.php:15`](../../../../../src/Controller/GardenBedsController.php#L15)
- REST `ANY /garden-beds/edit/*` · [PHP file `src/Controller/GardenBedsController.php`](+c+ontroller/+g+arden+b+eds+c+ontroller~2ephp.md) · [`src/Controller/GardenBedsController.php:23`](../../../../../src/Controller/GardenBedsController.php#L23)
- REST `ANY /garden-beds/view-all/*` · [PHP file `src/Controller/GardenBedsController.php`](+c+ontroller/+g+arden+b+eds+c+ontroller~2ephp.md) · [`src/Controller/GardenBedsController.php:19`](../../../../../src/Controller/GardenBedsController.php#L19)
- REST `ANY /pages/*` · [PHP file `src/Controller/PagesController.php`](+c+ontroller/+p+ages+c+ontroller~2ephp.md) · [`src/Controller/PagesController.php:8`](../../../../../src/Controller/PagesController.php#L8)
- REST `GET /admin` · [PHP file `src/Controller/Admin/DashboardController.php`](+c+ontroller/+a+dmin/+d+ashboard+c+ontroller~2ephp.md) · [`src/Controller/Admin/DashboardController.php:10`](../../../../../src/Controller/Admin/DashboardController.php#L10)
- REST `GET /admin/log/{id}` · [PHP file `src/Controller/Admin/Logs/EntriesController.php`](+c+ontroller/+a+dmin/+l+ogs/+e+ntries+c+ontroller~2ephp.md) · [`src/Controller/Admin/Logs/EntriesController.php:10`](../../../../../src/Controller/Admin/Logs/EntriesController.php#L10)
- REST `GET /api/harvests` · [PHP file `src/Controller/Api/HarvestsController.php`](+c+ontroller/+a+pi/+h+arvests+c+ontroller~2ephp.md) · [`src/Controller/Api/HarvestsController.php:10`](../../../../../src/Controller/Api/HarvestsController.php#L10)
- REST `PATCH /api/harvests/{id}` · [PHP file `src/Controller/Api/HarvestsController.php`](+c+ontroller/+a+pi/+h+arvests+c+ontroller~2ephp.md) · [`src/Controller/Api/HarvestsController.php:18`](../../../../../src/Controller/Api/HarvestsController.php#L18)
- REST `POST /api/harvests` · [PHP file `src/Controller/Api/HarvestsController.php`](+c+ontroller/+a+pi/+h+arvests+c+ontroller~2ephp.md) · [`src/Controller/Api/HarvestsController.php:14`](../../../../../src/Controller/Api/HarvestsController.php#L14)
- REST `PUT /api/harvests/{id}` · [PHP file `src/Controller/Api/HarvestsController.php`](+c+ontroller/+a+pi/+h+arvests+c+ontroller~2ephp.md) · [`src/Controller/Api/HarvestsController.php:18`](../../../../../src/Controller/Api/HarvestsController.php#L18)
- Page `Admin/Dashboard/index.php` · [PHP file `src/Controller/Admin/DashboardController.php`](+c+ontroller/+a+dmin/+d+ashboard+c+ontroller~2ephp.md) · [`templates/Admin/Dashboard/index.php`](../../../../../templates/Admin/Dashboard/index.php)
- Page `Admin/Dashboard/index.php` · [PHP file `src/Controller/Admin/Logs/EntriesController.php`](+c+ontroller/+a+dmin/+l+ogs/+e+ntries+c+ontroller~2ephp.md) · [`templates/Admin/Dashboard/index.php`](../../../../../templates/Admin/Dashboard/index.php)
- Page `GardenBeds/edit.php` · [PHP file `src/Controller/GardenBedsController.php`](+c+ontroller/+g+arden+b+eds+c+ontroller~2ephp.md) · [`templates/GardenBeds/edit.php`](../../../../../templates/GardenBeds/edit.php)
- Page `GardenBeds/form.php` · [PHP file `src/Controller/GardenBedsController.php`](+c+ontroller/+g+arden+b+eds+c+ontroller~2ephp.md) · [`templates/GardenBeds/form.php`](../../../../../templates/GardenBeds/form.php)
- Page `GardenBeds/index.php` · [PHP file `src/Controller/GardenBedsController.php`](+c+ontroller/+g+arden+b+eds+c+ontroller~2ephp.md) · [`templates/GardenBeds/index.php`](../../../../../templates/GardenBeds/index.php)
- Page `GardenBeds/view_all.php` · [PHP file `src/Controller/GardenBedsController.php`](+c+ontroller/+g+arden+b+eds+c+ontroller~2ephp.md) · [`templates/GardenBeds/view_all.php`](../../../../../templates/GardenBeds/view_all.php)

## Uses

- [templates `templates`](../templates.md) · exact · 3 relations of parts inside · [`src/Controller/Admin/DashboardController.php:10`](../../../../../src/Controller/Admin/DashboardController.php#L10)

## Used by

- [settings `config`](../config.md) · exact · 5 relations of parts inside · [`config/routes.php:18`](../../../../../config/routes.php#L18)
- [browser code `assets`](../assets.md) · approximate · 2 relations of parts inside · [`assets/beds.js:7`](../../../../../assets/beds.js#L7)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__assets["browser code assets"]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::this
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller
  php_app___Aroot__assets -.-> php_app___Aroot__src___Pc_Pontroller
  php_app___Aroot__src___Pc_Pontroller --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 5 parts inside, 3 related parts outside and 8 relations.

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__assets["browser code assets"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  subgraph php_app___Aroot__src___Pc_Pontroller ["CakePHP controllers Controller"]
    php_app___Aroot__src___Pc_Pontroller___Pa_Ppp_Pc_Pontroller_T2ephp["PHP file AppController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pg_Parden_Pb_Peds_Pc_Pontroller_T2ephp["PHP file GardenBedsController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pp_Pages_Pc_Pontroller_T2ephp["PHP file PagesController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin["folder Admin"]
    php_app___Aroot__src___Pc_Pontroller___Pa_Ppi["folder Api"]
  end
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pg_Parden_Pb_Peds_Pc_Pontroller_T2ephp
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pp_Pages_Pc_Pontroller_T2ephp
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Ppi
  php_app___Aroot__assets -.-> php_app___Aroot__src___Pc_Pontroller___Pg_Parden_Pb_Peds_Pc_Pontroller_T2ephp
  php_app___Aroot__assets -.-> php_app___Aroot__src___Pc_Pontroller___Pa_Ppi
  php_app___Aroot__src___Pc_Pontroller___Pg_Parden_Pb_Peds_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin --> php_app___Aroot__templates
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Controller/AppController.php`](+c+ontroller/+a+pp+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 0
- [PHP file `src/Controller/GardenBedsController.php`](+c+ontroller/+g+arden+b+eds+c+ontroller~2ephp.md) · Shows the beds of the garden and who has them. · uses 1, used by 2
- [PHP file `src/Controller/PagesController.php`](+c+ontroller/+p+ages+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 1
- [folder `src/Controller/Admin`](+c+ontroller/+a+dmin.md) · No description yet. · uses 1, used by 1
- [folder `src/Controller/Api`](+c+ontroller/+a+pi.md) · No description yet. · uses 0, used by 2
