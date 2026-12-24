---
type: Part
title: "PHP file src/Controller/Api/HarvestsController.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [CakePHP app `garden`](../../../../@root.md) › [folder `src`](../../../src.md) › [CakePHP controllers `src/Controller`](../../+c+ontroller.md) › [folder `src/Controller/Api`](../+a+pi.md) › PHP file `src/Controller/Api/HarvestsController.php`

# PHP file `src/Controller/Api/HarvestsController.php`

- Kind: PHP file
- Code: [`src/Controller/Api/HarvestsController.php`](../../../../../../../src/Controller/Api/HarvestsController.php)
- Base class: `AppController`

## What it does

No description yet.

## Entry points and pages

- REST `ANY /api/…/beds` · [`src/Controller/Api/HarvestsController.php:10`](../../../../../../../src/Controller/Api/HarvestsController.php#L10)
- REST `GET /api/harvests` · [`src/Controller/Api/HarvestsController.php:10`](../../../../../../../src/Controller/Api/HarvestsController.php#L10)
- REST `PATCH /api/harvests/{id}` · [`src/Controller/Api/HarvestsController.php:18`](../../../../../../../src/Controller/Api/HarvestsController.php#L18)
- REST `POST /api/harvests` · [`src/Controller/Api/HarvestsController.php:14`](../../../../../../../src/Controller/Api/HarvestsController.php#L14)
- REST `PUT /api/harvests/{id}` · [`src/Controller/Api/HarvestsController.php:18`](../../../../../../../src/Controller/Api/HarvestsController.php#L18)

## Uses

None.

## Used by

- [settings `config`](../../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:26`](../../../../../../../config/routes.php#L26)
- [browser code `assets`](../../../assets.md) · approximate · 1 relation of a part inside · [`assets/beds.js:7`](../../../../../../../assets/beds.js#L7)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__assets["browser code assets"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pa_Ppi___Ph_Parvests_Pc_Pontroller_T2ephp["PHP file HarvestsController.php"]:::this
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Ppi___Ph_Parvests_Pc_Pontroller_T2ephp
  php_app___Aroot__assets -.-> php_app___Aroot__src___Pc_Pontroller___Pa_Ppi___Ph_Parvests_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
