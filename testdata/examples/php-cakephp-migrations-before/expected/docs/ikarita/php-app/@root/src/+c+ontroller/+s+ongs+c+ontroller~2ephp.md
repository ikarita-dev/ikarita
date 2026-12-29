---
type: Part
title: "PHP file src/Controller/SongsController.php"
description: "Shows the songs that the choir knows."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `choir`](../../../@root.md) › [folder `src`](../../src.md) › [CakePHP controllers `src/Controller`](../+c+ontroller.md) › PHP file `src/Controller/SongsController.php`

# PHP file `src/Controller/SongsController.php`

- Kind: PHP file
- Code: [`src/Controller/SongsController.php`](../../../../../../src/Controller/SongsController.php)
- Base class: `AppController`

## What it does

> Shows the songs that the choir knows.

## Entry points and pages

- REST `ANY /` · [`src/Controller/SongsController.php:10`](../../../../../../src/Controller/SongsController.php#L10)
- Page `Songs/index.php` · [`templates/Songs/index.php`](../../../../../../templates/Songs/index.php)

## Uses

- [folder `src/Model`](../+m+odel.md) · approximate · 1 relation of a part inside · [`src/Controller/SongsController.php:12`](../../../../../../src/Controller/SongsController.php#L12)
- [templates `templates`](../../templates.md) · exact · 1 relation of a part inside · [`src/Controller/SongsController.php:10`](../../../../../../src/Controller/SongsController.php#L10)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:7`](../../../../../../config/routes.php#L7)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Ps_Pongs_Pc_Pontroller_T2ephp["PHP file SongsController.php"]:::this
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Ps_Pongs_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Ps_Pongs_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Ps_Pongs_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
