---
type: Part
title: "PHP file src/Controller/ReportsController.php"
description: "Counts the work of a month."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `bike-workshop`](../../../@root.md) › [folder `src`](../../src.md) › [CakePHP controllers `src/Controller`](../+c+ontroller.md) › PHP file `src/Controller/ReportsController.php`

# PHP file `src/Controller/ReportsController.php`

- Kind: PHP file
- Code: [`src/Controller/ReportsController.php`](../../../../../../src/Controller/ReportsController.php)
- Base class: `AppController`

## What it does

> Counts the work of a month.

## Entry points and pages

- REST `ANY /reports/compare/{table}` · [`src/Controller/ReportsController.php:34`](../../../../../../src/Controller/ReportsController.php#L34)
- REST `ANY /reports/month` · [`src/Controller/ReportsController.php:12`](../../../../../../src/Controller/ReportsController.php#L12)
- REST `ANY /reports/parts` · [`src/Controller/ReportsController.php:23`](../../../../../../src/Controller/ReportsController.php#L23)

## Uses

None.

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:17`](../../../../../../config/routes.php#L17)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pr_Peports_Pc_Pontroller_T2ephp["PHP file ReportsController.php"]:::this
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pr_Peports_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
