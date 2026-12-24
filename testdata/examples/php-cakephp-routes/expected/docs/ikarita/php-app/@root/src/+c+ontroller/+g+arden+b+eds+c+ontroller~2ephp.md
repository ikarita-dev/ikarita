---
type: Part
title: "PHP file src/Controller/GardenBedsController.php"
description: "Shows the beds of the garden and who has them."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `garden`](../../../@root.md) › [folder `src`](../../src.md) › [CakePHP controllers `src/Controller`](../+c+ontroller.md) › PHP file `src/Controller/GardenBedsController.php`

# PHP file `src/Controller/GardenBedsController.php`

- Kind: PHP file
- Code: [`src/Controller/GardenBedsController.php`](../../../../../../src/Controller/GardenBedsController.php)
- Base class: `AppController`

## What it does

> Shows the beds of the garden and who has them.

## Entry points and pages

- REST `ANY /garden-beds` · [`src/Controller/GardenBedsController.php:15`](../../../../../../src/Controller/GardenBedsController.php#L15)
- REST `ANY /garden-beds/edit/*` · [`src/Controller/GardenBedsController.php:23`](../../../../../../src/Controller/GardenBedsController.php#L23)
- REST `ANY /garden-beds/view-all/*` · [`src/Controller/GardenBedsController.php:19`](../../../../../../src/Controller/GardenBedsController.php#L19)
- Page `GardenBeds/edit.php` · [`templates/GardenBeds/edit.php`](../../../../../../templates/GardenBeds/edit.php)
- Page `GardenBeds/form.php` · [`templates/GardenBeds/form.php`](../../../../../../templates/GardenBeds/form.php)
- Page `GardenBeds/index.php` · [`templates/GardenBeds/index.php`](../../../../../../templates/GardenBeds/index.php)
- Page `GardenBeds/view_all.php` · [`templates/GardenBeds/view_all.php`](../../../../../../templates/GardenBeds/view_all.php)

## Uses

- [templates `templates`](../../templates.md) · exact · 1 relation of a part inside · [`src/Controller/GardenBedsController.php:15`](../../../../../../src/Controller/GardenBedsController.php#L15)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:14`](../../../../../../config/routes.php#L14)
- [browser code `assets`](../../assets.md) · approximate · 1 relation of a part inside · [`assets/beds.js:3`](../../../../../../assets/beds.js#L3)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__assets["browser code assets"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pg_Parden_Pb_Peds_Pc_Pontroller_T2ephp["PHP file GardenBedsController.php"]:::this
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pg_Parden_Pb_Peds_Pc_Pontroller_T2ephp
  php_app___Aroot__assets -.-> php_app___Aroot__src___Pc_Pontroller___Pg_Parden_Pb_Peds_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Pg_Parden_Pb_Peds_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
