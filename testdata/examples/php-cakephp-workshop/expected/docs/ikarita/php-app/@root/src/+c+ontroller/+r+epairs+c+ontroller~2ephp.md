---
type: Part
title: "PHP file src/Controller/RepairsController.php"
description: "Takes a bike in, and gives it back."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `bike-workshop`](../../../@root.md) › [folder `src`](../../src.md) › [CakePHP controllers `src/Controller`](../+c+ontroller.md) › PHP file `src/Controller/RepairsController.php`

# PHP file `src/Controller/RepairsController.php`

- Kind: PHP file
- Code: [`src/Controller/RepairsController.php`](../../../../../../src/Controller/RepairsController.php)
- Base class: `AppController`

## What it does

> Takes a bike in, and gives it back.

## Entry points and pages

- REST `ANY /repairs` · [`src/Controller/RepairsController.php:12`](../../../../../../src/Controller/RepairsController.php#L12)
- REST `ANY /repairs/add` · [`src/Controller/RepairsController.php:23`](../../../../../../src/Controller/RepairsController.php#L23)
- REST `ANY /repairs/{id}` · [`src/Controller/RepairsController.php:17`](../../../../../../src/Controller/RepairsController.php#L17)
- REST `ANY /repairs/{id}/close` · [`src/Controller/RepairsController.php:31`](../../../../../../src/Controller/RepairsController.php#L31)
- REST `ANY /repairs/{id}/delete` · [`src/Controller/RepairsController.php:38`](../../../../../../src/Controller/RepairsController.php#L38)
- Page `Repairs/index.php` · [`templates/Repairs/index.php`](../../../../../../templates/Repairs/index.php)
- Page `Repairs/view.php` · [`templates/Repairs/view.php`](../../../../../../templates/Repairs/view.php)

## Uses

- [folder `src/Model`](../+m+odel.md) · approximate · 1 relation of a part inside · [`src/Controller/RepairsController.php:19`](../../../../../../src/Controller/RepairsController.php#L19)
- [folder `src/Service`](../+s+ervice.md) · exact · 1 relation of a part inside · [`src/Controller/RepairsController.php:5`](../../../../../../src/Controller/RepairsController.php#L5)
- [templates `templates`](../../templates.md) · exact · 1 relation of a part inside · [`src/Controller/RepairsController.php:12`](../../../../../../src/Controller/RepairsController.php#L12)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:12`](../../../../../../config/routes.php#L12)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pr_Pepairs_Pc_Pontroller_T2ephp["PHP file RepairsController.php"]:::this
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  php_app___Aroot__src___Ps_Pervice["folder Service"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pr_Pepairs_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Pr_Pepairs_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Pr_Pepairs_Pc_Pontroller_T2ephp --> php_app___Aroot__src___Ps_Pervice
  php_app___Aroot__src___Pc_Pontroller___Pr_Pepairs_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
