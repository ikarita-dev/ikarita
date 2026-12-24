---
type: Part
title: "CakePHP app garden"
description: "The beds and the harvests of a shared garden."
x-ikarita-format: "1"
---

[Map](../README.md) › CakePHP app `garden`

# CakePHP app `garden`

- Kind: CakePHP app
- Output: website
- Code: [`composer.json`](../../../composer.json)
- Tags: `cakephp/cakephp`, `vite`

## What it does

The `description` in `composer.json`: The beds and the harvests of a shared garden.

Not on the map: 1 script, 1 configuration file.

## Entry points and pages

- REST `ANY /` · [PHP file `src/Controller/PagesController.php`](@root/src/+c+ontroller/+p+ages+c+ontroller~2ephp.md) · [`src/Controller/PagesController.php:8`](../../../src/Controller/PagesController.php#L8)
- REST `ANY /api/…/beds` · [PHP file `src/Controller/Api/HarvestsController.php`](@root/src/+c+ontroller/+a+pi/+h+arvests+c+ontroller~2ephp.md) · [`src/Controller/Api/HarvestsController.php:10`](../../../src/Controller/Api/HarvestsController.php#L10)
- REST `ANY /garden-beds` · [PHP file `src/Controller/GardenBedsController.php`](@root/src/+c+ontroller/+g+arden+b+eds+c+ontroller~2ephp.md) · [`src/Controller/GardenBedsController.php:15`](../../../src/Controller/GardenBedsController.php#L15)
- REST `ANY /garden-beds/edit/*` · [PHP file `src/Controller/GardenBedsController.php`](@root/src/+c+ontroller/+g+arden+b+eds+c+ontroller~2ephp.md) · [`src/Controller/GardenBedsController.php:23`](../../../src/Controller/GardenBedsController.php#L23)
- REST `ANY /garden-beds/view-all/*` · [PHP file `src/Controller/GardenBedsController.php`](@root/src/+c+ontroller/+g+arden+b+eds+c+ontroller~2ephp.md) · [`src/Controller/GardenBedsController.php:19`](../../../src/Controller/GardenBedsController.php#L19)
- REST `ANY /pages/*` · [PHP file `src/Controller/PagesController.php`](@root/src/+c+ontroller/+p+ages+c+ontroller~2ephp.md) · [`src/Controller/PagesController.php:8`](../../../src/Controller/PagesController.php#L8)
- REST `ANY /seeds/packets` · [PHP file `plugins/Seeds/src/Controller/PacketsController.php`](@root/plugins/+s+eeds/src/+c+ontroller/+p+ackets+c+ontroller~2ephp.md) · [`plugins/Seeds/src/Controller/PacketsController.php:10`](../../../plugins/Seeds/src/Controller/PacketsController.php#L10)
- REST `GET /admin` · [PHP file `src/Controller/Admin/DashboardController.php`](@root/src/+c+ontroller/+a+dmin/+d+ashboard+c+ontroller~2ephp.md) · [`src/Controller/Admin/DashboardController.php:10`](../../../src/Controller/Admin/DashboardController.php#L10)
- REST `GET /admin/log/{id}` · [PHP file `src/Controller/Admin/Logs/EntriesController.php`](@root/src/+c+ontroller/+a+dmin/+l+ogs/+e+ntries+c+ontroller~2ephp.md) · [`src/Controller/Admin/Logs/EntriesController.php:10`](../../../src/Controller/Admin/Logs/EntriesController.php#L10)
- REST `GET /api/harvests` · [PHP file `src/Controller/Api/HarvestsController.php`](@root/src/+c+ontroller/+a+pi/+h+arvests+c+ontroller~2ephp.md) · [`src/Controller/Api/HarvestsController.php:10`](../../../src/Controller/Api/HarvestsController.php#L10)
- REST `PATCH /api/harvests/{id}` · [PHP file `src/Controller/Api/HarvestsController.php`](@root/src/+c+ontroller/+a+pi/+h+arvests+c+ontroller~2ephp.md) · [`src/Controller/Api/HarvestsController.php:18`](../../../src/Controller/Api/HarvestsController.php#L18)
- REST `POST /api/harvests` · [PHP file `src/Controller/Api/HarvestsController.php`](@root/src/+c+ontroller/+a+pi/+h+arvests+c+ontroller~2ephp.md) · [`src/Controller/Api/HarvestsController.php:14`](../../../src/Controller/Api/HarvestsController.php#L14)
- REST `PUT /api/harvests/{id}` · [PHP file `src/Controller/Api/HarvestsController.php`](@root/src/+c+ontroller/+a+pi/+h+arvests+c+ontroller~2ephp.md) · [`src/Controller/Api/HarvestsController.php:18`](../../../src/Controller/Api/HarvestsController.php#L18)
- CLI `count_harvests` · [PHP file `src/Command/CountHarvestsCommand.php`](@root/src/+c+ommand/+c+ount+h+arvests+c+ommand~2ephp.md) · [`src/Command/CountHarvestsCommand.php:8`](../../../src/Command/CountHarvestsCommand.php#L8)
- CLI `garden water` · [PHP file `src/Command/WaterCommand.php`](@root/src/+c+ommand/+w+ater+c+ommand~2ephp.md) · [`src/Command/WaterCommand.php:11`](../../../src/Command/WaterCommand.php#L11)
- CLI `season:open` · [PHP file `src/Command/SeasonCommand.php`](@root/src/+c+ommand/+s+eason+c+ommand~2ephp.md) · [`src/Command/SeasonCommand.php:8`](../../../src/Command/SeasonCommand.php#L8)
- CLI `sort` · [PHP file `plugins/Seeds/src/Command/SortCommand.php`](@root/plugins/+s+eeds/src/+c+ommand/+s+ort+c+ommand~2ephp.md) · [`plugins/Seeds/src/Command/SortCommand.php:8`](../../../plugins/Seeds/src/Command/SortCommand.php#L8)
- CLI `…` · [PHP file `src/Command/SecretCommand.php`](@root/src/+c+ommand/+s+ecret+c+ommand~2ephp.md) · [`src/Command/SecretCommand.php:8`](../../../src/Command/SecretCommand.php#L8)
- Page `Admin/Dashboard/index.php` · [PHP file `src/Controller/Admin/DashboardController.php`](@root/src/+c+ontroller/+a+dmin/+d+ashboard+c+ontroller~2ephp.md) · [`templates/Admin/Dashboard/index.php`](../../../templates/Admin/Dashboard/index.php)
- Page `Admin/Dashboard/index.php` · [PHP file `src/Controller/Admin/Logs/EntriesController.php`](@root/src/+c+ontroller/+a+dmin/+l+ogs/+e+ntries+c+ontroller~2ephp.md) · [`templates/Admin/Dashboard/index.php`](../../../templates/Admin/Dashboard/index.php)
- Page `GardenBeds/edit.php` · [PHP file `src/Controller/GardenBedsController.php`](@root/src/+c+ontroller/+g+arden+b+eds+c+ontroller~2ephp.md) · [`templates/GardenBeds/edit.php`](../../../templates/GardenBeds/edit.php)
- Page `GardenBeds/form.php` · [PHP file `src/Controller/GardenBedsController.php`](@root/src/+c+ontroller/+g+arden+b+eds+c+ontroller~2ephp.md) · [`templates/GardenBeds/form.php`](../../../templates/GardenBeds/form.php)
- Page `GardenBeds/index.php` · [PHP file `src/Controller/GardenBedsController.php`](@root/src/+c+ontroller/+g+arden+b+eds+c+ontroller~2ephp.md) · [`templates/GardenBeds/index.php`](../../../templates/GardenBeds/index.php)
- Page `GardenBeds/view_all.php` · [PHP file `src/Controller/GardenBedsController.php`](@root/src/+c+ontroller/+g+arden+b+eds+c+ontroller~2ephp.md) · [`templates/GardenBeds/view_all.php`](../../../templates/GardenBeds/view_all.php)
- Page `Packets/index.php` · [PHP file `plugins/Seeds/src/Controller/PacketsController.php`](@root/plugins/+s+eeds/src/+c+ontroller/+p+ackets+c+ontroller~2ephp.md) · [`plugins/Seeds/templates/Packets/index.php`](../../../plugins/Seeds/templates/Packets/index.php)
- Page `email/html/bed_free.php` · [PHP file `src/Mailer/BedMailer.php`](@root/src/+m+ailer/+b+ed+m+ailer~2ephp.md) · [`templates/email/html/bed_free.php`](../../../templates/email/html/bed_free.php)
- Page `email/text/bed_free.php` · [PHP file `src/Mailer/BedMailer.php`](@root/src/+m+ailer/+b+ed+m+ailer~2ephp.md) · [`templates/email/text/bed_free.php`](../../../templates/email/text/bed_free.php)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 5 parts inside, 0 related parts outside and 4 relations.

```mermaid
flowchart TB
  subgraph php_app___Aroot ["CakePHP app garden · website"]
    php_app___Aroot__config["settings config"]
    php_app___Aroot__assets["browser code assets"]
    php_app___Aroot__plugins["CakePHP plugins plugins"]
    php_app___Aroot__src["folder src"]
    php_app___Aroot__templates["templates templates"]
  end
  php_app___Aroot__config --> php_app___Aroot__src
  php_app___Aroot__assets -.-> php_app___Aroot__src
  php_app___Aroot__plugins --> php_app___Aroot__templates
  php_app___Aroot__src --> php_app___Aroot__templates
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `1 .php`. · uses 1, used by 0
- [browser code `assets`](@root/assets.md) · No description yet. · uses 1, used by 0
- [CakePHP plugins `plugins`](@root/plugins.md) · No description yet. · uses 1, used by 0

### Row 2

- [folder `src`](@root/src.md) · No description yet. · uses 1, used by 2
- [templates `templates`](@root/templates.md) · Templates: files `10 .php`. · uses 0, used by 2
