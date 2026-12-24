---
type: Part
title: "folder src/Controller/Api"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `garden`](../../../@root.md) › [folder `src`](../../src.md) › [CakePHP controllers `src/Controller`](../+c+ontroller.md) › folder `src/Controller/Api`

# folder `src/Controller/Api`

- Kind: folder
- Code: [`src/Controller/Api/HarvestsController.php`](../../../../../../src/Controller/Api/HarvestsController.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /api/…/beds` · [PHP file `src/Controller/Api/HarvestsController.php`](+a+pi/+h+arvests+c+ontroller~2ephp.md) · [`src/Controller/Api/HarvestsController.php:10`](../../../../../../src/Controller/Api/HarvestsController.php#L10)
- REST `GET /api/harvests` · [PHP file `src/Controller/Api/HarvestsController.php`](+a+pi/+h+arvests+c+ontroller~2ephp.md) · [`src/Controller/Api/HarvestsController.php:10`](../../../../../../src/Controller/Api/HarvestsController.php#L10)
- REST `PATCH /api/harvests/{id}` · [PHP file `src/Controller/Api/HarvestsController.php`](+a+pi/+h+arvests+c+ontroller~2ephp.md) · [`src/Controller/Api/HarvestsController.php:18`](../../../../../../src/Controller/Api/HarvestsController.php#L18)
- REST `POST /api/harvests` · [PHP file `src/Controller/Api/HarvestsController.php`](+a+pi/+h+arvests+c+ontroller~2ephp.md) · [`src/Controller/Api/HarvestsController.php:14`](../../../../../../src/Controller/Api/HarvestsController.php#L14)
- REST `PUT /api/harvests/{id}` · [PHP file `src/Controller/Api/HarvestsController.php`](+a+pi/+h+arvests+c+ontroller~2ephp.md) · [`src/Controller/Api/HarvestsController.php:18`](../../../../../../src/Controller/Api/HarvestsController.php#L18)

## Uses

None.

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:26`](../../../../../../config/routes.php#L26)
- [browser code `assets`](../../assets.md) · approximate · 1 relation of a part inside · [`assets/beds.js:7`](../../../../../../assets/beds.js#L7)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__assets["browser code assets"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pa_Ppi["folder Api"]:::this
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Ppi
  php_app___Aroot__assets -.-> php_app___Aroot__src___Pc_Pontroller___Pa_Ppi
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__assets["browser code assets"]:::outside
  subgraph php_app___Aroot__src___Pc_Pontroller___Pa_Ppi ["folder Api"]
    php_app___Aroot__src___Pc_Pontroller___Pa_Ppi___Ph_Parvests_Pc_Pontroller_T2ephp["PHP file HarvestsController.php"]
  end
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Ppi___Ph_Parvests_Pc_Pontroller_T2ephp
  php_app___Aroot__assets -.-> php_app___Aroot__src___Pc_Pontroller___Pa_Ppi___Ph_Parvests_Pc_Pontroller_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Controller/Api/HarvestsController.php`](+a+pi/+h+arvests+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 2
