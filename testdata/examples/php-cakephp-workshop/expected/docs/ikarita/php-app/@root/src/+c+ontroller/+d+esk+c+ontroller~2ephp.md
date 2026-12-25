---
type: Part
title: "PHP file src/Controller/DeskController.php"
description: "Shows the work of today."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `bike-workshop`](../../../@root.md) › [folder `src`](../../src.md) › [CakePHP controllers `src/Controller`](../+c+ontroller.md) › PHP file `src/Controller/DeskController.php`

# PHP file `src/Controller/DeskController.php`

- Kind: PHP file
- Code: [`src/Controller/DeskController.php`](../../../../../../src/Controller/DeskController.php)
- Base class: `AppController`

## What it does

> Shows the work of today.

## Entry points and pages

- REST `ANY /` · [`src/Controller/DeskController.php:12`](../../../../../../src/Controller/DeskController.php#L12)
- REST `ANY /export/{table}` · [`src/Controller/DeskController.php:17`](../../../../../../src/Controller/DeskController.php#L17)
- REST `ANY /help` · [`src/Controller/DeskController.php:22`](../../../../../../src/Controller/DeskController.php#L22)
- Page `Desk/help.php` · [`templates/Desk/help.php`](../../../../../../templates/Desk/help.php)
- Page `Desk/index.php` · [`templates/Desk/index.php`](../../../../../../templates/Desk/index.php)

## Uses

- [templates `templates`](../../templates.md) · exact · 1 relation of a part inside · [`src/Controller/DeskController.php:12`](../../../../../../src/Controller/DeskController.php#L12)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:7`](../../../../../../config/routes.php#L7)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pd_Pesk_Pc_Pontroller_T2ephp["PHP file DeskController.php"]:::this
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pd_Pesk_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Pd_Pesk_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
