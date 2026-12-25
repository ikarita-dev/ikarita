---
type: Part
title: "PHP file src/Controller/BikesController.php"
description: "Finds a bike and shows it."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `bike-workshop`](../../../@root.md) › [folder `src`](../../src.md) › [CakePHP controllers `src/Controller`](../+c+ontroller.md) › PHP file `src/Controller/BikesController.php`

# PHP file `src/Controller/BikesController.php`

- Kind: PHP file
- Code: [`src/Controller/BikesController.php`](../../../../../../src/Controller/BikesController.php)
- Base class: `AppController`

## What it does

> Finds a bike and shows it.

## Entry points and pages

- REST `ANY /bikes` · [`src/Controller/BikesController.php:10`](../../../../../../src/Controller/BikesController.php#L10)
- REST `ANY /bikes/{id}` · [`src/Controller/BikesController.php:16`](../../../../../../src/Controller/BikesController.php#L16)
- Page `Bikes/search.php` · [`templates/Bikes/search.php`](../../../../../../templates/Bikes/search.php)
- Page `Bikes/view.php` · [`templates/Bikes/view.php`](../../../../../../templates/Bikes/view.php)

## Uses

- [folder `src/Model`](../+m+odel.md) · approximate · 1 relation of a part inside · [`src/Controller/BikesController.php:12`](../../../../../../src/Controller/BikesController.php#L12)
- [templates `templates`](../../templates.md) · exact · 1 relation of a part inside · [`src/Controller/BikesController.php:10`](../../../../../../src/Controller/BikesController.php#L10)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:8`](../../../../../../config/routes.php#L8)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pb_Pikes_Pc_Pontroller_T2ephp["PHP file BikesController.php"]:::this
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pb_Pikes_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Pb_Pikes_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Pb_Pikes_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
