---
type: Part
title: "PHP file src/Controller/ConcertsController.php"
description: "Shows a concert, and cancels it."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `choir`](../../../@root.md) › [folder `src`](../../src.md) › [CakePHP controllers `src/Controller`](../+c+ontroller.md) › PHP file `src/Controller/ConcertsController.php`

# PHP file `src/Controller/ConcertsController.php`

- Kind: PHP file
- Code: [`src/Controller/ConcertsController.php`](../../../../../../src/Controller/ConcertsController.php)
- Base class: `AppController`

## What it does

> Shows a concert, and cancels it.

## Entry points and pages

- REST `ANY /concerts/{id}` · [`src/Controller/ConcertsController.php:10`](../../../../../../src/Controller/ConcertsController.php#L10)
- REST `ANY /concerts/{id}/cancel` · [`src/Controller/ConcertsController.php:16`](../../../../../../src/Controller/ConcertsController.php#L16)
- Page `Concerts/view.php` · [`templates/Concerts/view.php`](../../../../../../templates/Concerts/view.php)

## Uses

- [folder `src/Model`](../+m+odel.md) · approximate · 2 relations of parts inside · [`src/Controller/ConcertsController.php:12`](../../../../../../src/Controller/ConcertsController.php#L12)
- [templates `templates`](../../templates.md) · exact · 1 relation of a part inside · [`src/Controller/ConcertsController.php:10`](../../../../../../src/Controller/ConcertsController.php#L10)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:8`](../../../../../../config/routes.php#L8)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pc_Poncerts_Pc_Pontroller_T2ephp["PHP file ConcertsController.php"]:::this
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pc_Poncerts_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Pc_Poncerts_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Pc_Poncerts_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
