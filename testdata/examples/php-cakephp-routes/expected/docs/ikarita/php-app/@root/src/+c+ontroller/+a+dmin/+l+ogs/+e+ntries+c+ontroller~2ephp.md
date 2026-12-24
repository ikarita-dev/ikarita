---
type: Part
title: "PHP file src/Controller/Admin/Logs/EntriesController.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../../README.md) › [CakePHP app `garden`](../../../../../@root.md) › [folder `src`](../../../../src.md) › [CakePHP controllers `src/Controller`](../../../+c+ontroller.md) › [folder `src/Controller/Admin`](../../+a+dmin.md) › [folder `src/Controller/Admin/Logs`](../+l+ogs.md) › PHP file `src/Controller/Admin/Logs/EntriesController.php`

# PHP file `src/Controller/Admin/Logs/EntriesController.php`

- Kind: PHP file
- Code: [`src/Controller/Admin/Logs/EntriesController.php`](../../../../../../../../src/Controller/Admin/Logs/EntriesController.php)
- Base class: `AppController`

## What it does

No description yet.

## Entry points and pages

- REST `GET /admin/log/{id}` · [`src/Controller/Admin/Logs/EntriesController.php:10`](../../../../../../../../src/Controller/Admin/Logs/EntriesController.php#L10)
- Page `Admin/Dashboard/index.php` · [`templates/Admin/Dashboard/index.php`](../../../../../../../../templates/Admin/Dashboard/index.php)

## Uses

- [templates `templates`](../../../../templates.md) · exact · 1 relation of a part inside · [`src/Controller/Admin/Logs/EntriesController.php:12`](../../../../../../../../src/Controller/Admin/Logs/EntriesController.php#L12)

## Used by

- [settings `config`](../../../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:21`](../../../../../../../../config/routes.php#L21)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pl_Pogs___Pe_Pntries_Pc_Pontroller_T2ephp["PHP file EntriesController.php"]:::this
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pl_Pogs___Pe_Pntries_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pl_Pogs___Pe_Pntries_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
