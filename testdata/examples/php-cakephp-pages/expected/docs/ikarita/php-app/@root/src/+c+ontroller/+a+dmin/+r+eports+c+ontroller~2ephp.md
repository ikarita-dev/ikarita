---
type: Part
title: "PHP file src/Controller/Admin/ReportsController.php"
description: "Shows the numbers of the month to the staff."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [CakePHP app `reading-room`](../../../../@root.md) › [folder `src`](../../../src.md) › [CakePHP controllers `src/Controller`](../../+c+ontroller.md) › [folder `src/Controller/Admin`](../+a+dmin.md) › PHP file `src/Controller/Admin/ReportsController.php`

# PHP file `src/Controller/Admin/ReportsController.php`

- Kind: PHP file
- Code: [`src/Controller/Admin/ReportsController.php`](../../../../../../../src/Controller/Admin/ReportsController.php)
- Base class: `AppController`

## What it does

> Shows the numbers of the month to the staff.

## Entry points and pages

- REST `ANY /admin/reports` · [`src/Controller/Admin/ReportsController.php:12`](../../../../../../../src/Controller/Admin/ReportsController.php#L12)
- Page `Admin/Reports/index.php` · [`templates/Admin/Reports/index.php`](../../../../../../../templates/Admin/Reports/index.php)

## Uses

- [folder `src/Model`](../../+m+odel.md) · approximate · 1 relation of a part inside · [`src/Controller/Admin/ReportsController.php:14`](../../../../../../../src/Controller/Admin/ReportsController.php#L14)
- [templates `templates`](../../../templates.md) · exact · 1 relation of a part inside · [`src/Controller/Admin/ReportsController.php:12`](../../../../../../../src/Controller/Admin/ReportsController.php#L12)

## Used by

- [settings `config`](../../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:17`](../../../../../../../config/routes.php#L17)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pr_Peports_Pc_Pontroller_T2ephp["PHP file ReportsController.php"]:::this
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pr_Peports_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pr_Peports_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pr_Peports_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
