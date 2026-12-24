---
type: Part
title: "PHP file src/Controller/Admin/DashboardController.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [CakePHP app `garden`](../../../../@root.md) › [folder `src`](../../../src.md) › [CakePHP controllers `src/Controller`](../../+c+ontroller.md) › [folder `src/Controller/Admin`](../+a+dmin.md) › PHP file `src/Controller/Admin/DashboardController.php`

# PHP file `src/Controller/Admin/DashboardController.php`

- Kind: PHP file
- Code: [`src/Controller/Admin/DashboardController.php`](../../../../../../../src/Controller/Admin/DashboardController.php)
- Base class: `AppController`

## What it does

No description yet.

## Entry points and pages

- REST `GET /admin` · [`src/Controller/Admin/DashboardController.php:10`](../../../../../../../src/Controller/Admin/DashboardController.php#L10)
- Page `Admin/Dashboard/index.php` · [`templates/Admin/Dashboard/index.php`](../../../../../../../templates/Admin/Dashboard/index.php)

## Uses

- [templates `templates`](../../../templates.md) · exact · 1 relation of a part inside · [`src/Controller/Admin/DashboardController.php:10`](../../../../../../../src/Controller/Admin/DashboardController.php#L10)

## Used by

- [settings `config`](../../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:18`](../../../../../../../config/routes.php#L18)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pd_Pashboard_Pc_Pontroller_T2ephp["PHP file DashboardController.php"]:::this
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pd_Pashboard_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pd_Pashboard_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
