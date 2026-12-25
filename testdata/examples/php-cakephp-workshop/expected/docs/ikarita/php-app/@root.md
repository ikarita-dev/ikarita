---
type: Part
title: "CakePHP app bike-workshop"
description: "A bike workshop: the bikes, their repairs and their parts."
x-ikarita-format: "1"
---

[Map](../README.md) › CakePHP app `bike-workshop`

# CakePHP app `bike-workshop`

- Kind: CakePHP app
- Output: website
- Code: [`composer.json`](../../../composer.json)
- Tags: `cakephp/cakephp`

## What it does

The `description` in `composer.json`: A bike workshop: the bikes, their repairs and their parts.

Not on the map: 1 script, 1 configuration file.

## Entry points and pages

- REST `ANY /` · [PHP file `src/Controller/DeskController.php`](@root/src/+c+ontroller/+d+esk+c+ontroller~2ephp.md) · [`src/Controller/DeskController.php:12`](../../../src/Controller/DeskController.php#L12)
- REST `ANY /bikes` · [PHP file `src/Controller/BikesController.php`](@root/src/+c+ontroller/+b+ikes+c+ontroller~2ephp.md) · [`src/Controller/BikesController.php:10`](../../../src/Controller/BikesController.php#L10)
- REST `ANY /bikes/{id}` · [PHP file `src/Controller/BikesController.php`](@root/src/+c+ontroller/+b+ikes+c+ontroller~2ephp.md) · [`src/Controller/BikesController.php:16`](../../../src/Controller/BikesController.php#L16)
- REST `ANY /export/{table}` · [PHP file `src/Controller/DeskController.php`](@root/src/+c+ontroller/+d+esk+c+ontroller~2ephp.md) · [`src/Controller/DeskController.php:17`](../../../src/Controller/DeskController.php#L17)
- REST `ANY /help` · [PHP file `src/Controller/DeskController.php`](@root/src/+c+ontroller/+d+esk+c+ontroller~2ephp.md) · [`src/Controller/DeskController.php:22`](../../../src/Controller/DeskController.php#L22)
- REST `ANY /repairs` · [PHP file `src/Controller/RepairsController.php`](@root/src/+c+ontroller/+r+epairs+c+ontroller~2ephp.md) · [`src/Controller/RepairsController.php:12`](../../../src/Controller/RepairsController.php#L12)
- REST `ANY /repairs/add` · [PHP file `src/Controller/RepairsController.php`](@root/src/+c+ontroller/+r+epairs+c+ontroller~2ephp.md) · [`src/Controller/RepairsController.php:23`](../../../src/Controller/RepairsController.php#L23)
- REST `ANY /repairs/{id}` · [PHP file `src/Controller/RepairsController.php`](@root/src/+c+ontroller/+r+epairs+c+ontroller~2ephp.md) · [`src/Controller/RepairsController.php:17`](../../../src/Controller/RepairsController.php#L17)
- REST `ANY /repairs/{id}/close` · [PHP file `src/Controller/RepairsController.php`](@root/src/+c+ontroller/+r+epairs+c+ontroller~2ephp.md) · [`src/Controller/RepairsController.php:31`](../../../src/Controller/RepairsController.php#L31)
- REST `ANY /repairs/{id}/delete` · [PHP file `src/Controller/RepairsController.php`](@root/src/+c+ontroller/+r+epairs+c+ontroller~2ephp.md) · [`src/Controller/RepairsController.php:38`](../../../src/Controller/RepairsController.php#L38)
- REST `ANY /reports/compare/{table}` · [PHP file `src/Controller/ReportsController.php`](@root/src/+c+ontroller/+r+eports+c+ontroller~2ephp.md) · [`src/Controller/ReportsController.php:34`](../../../src/Controller/ReportsController.php#L34)
- REST `ANY /reports/month` · [PHP file `src/Controller/ReportsController.php`](@root/src/+c+ontroller/+r+eports+c+ontroller~2ephp.md) · [`src/Controller/ReportsController.php:12`](../../../src/Controller/ReportsController.php#L12)
- REST `ANY /reports/parts` · [PHP file `src/Controller/ReportsController.php`](@root/src/+c+ontroller/+r+eports+c+ontroller~2ephp.md) · [`src/Controller/ReportsController.php:23`](../../../src/Controller/ReportsController.php#L23)
- Page `Bikes/search.php` · [PHP file `src/Controller/BikesController.php`](@root/src/+c+ontroller/+b+ikes+c+ontroller~2ephp.md) · [`templates/Bikes/search.php`](../../../templates/Bikes/search.php)
- Page `Bikes/view.php` · [PHP file `src/Controller/BikesController.php`](@root/src/+c+ontroller/+b+ikes+c+ontroller~2ephp.md) · [`templates/Bikes/view.php`](../../../templates/Bikes/view.php)
- Page `Desk/help.php` · [PHP file `src/Controller/DeskController.php`](@root/src/+c+ontroller/+d+esk+c+ontroller~2ephp.md) · [`templates/Desk/help.php`](../../../templates/Desk/help.php)
- Page `Desk/index.php` · [PHP file `src/Controller/DeskController.php`](@root/src/+c+ontroller/+d+esk+c+ontroller~2ephp.md) · [`templates/Desk/index.php`](../../../templates/Desk/index.php)
- Page `Repairs/index.php` · [PHP file `src/Controller/RepairsController.php`](@root/src/+c+ontroller/+r+epairs+c+ontroller~2ephp.md) · [`templates/Repairs/index.php`](../../../templates/Repairs/index.php)
- Page `Repairs/view.php` · [PHP file `src/Controller/RepairsController.php`](@root/src/+c+ontroller/+r+epairs+c+ontroller~2ephp.md) · [`templates/Repairs/view.php`](../../../templates/Repairs/view.php)

## Uses

- [MySQL database `MySQL`](../data-store/database-mysql.md) · exact · 5 relations of parts inside · [`src/Model/Table/BikesTable.php:5`](../../../src/Model/Table/BikesTable.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]
  php_app___Aroot("CakePHP app bike-workshop · website"):::this
  php_app___Aroot --> data_store__database_mysql
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 1 related part outside and 4 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  subgraph php_app___Aroot ["CakePHP app bike-workshop · website"]
    php_app___Aroot__config["settings config"]
    php_app___Aroot__src["folder src"]
    php_app___Aroot__webroot["static folder webroot"]
    php_app___Aroot__templates["templates templates"]
  end
  php_app___Aroot__config --> php_app___Aroot__src
  php_app___Aroot__src --> data_store__database_mysql
  php_app___Aroot__src --> php_app___Aroot__templates
  php_app___Aroot__templates --> php_app___Aroot__webroot
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `1 .php`. · uses 1, used by 0

### Row 2

- [folder `src`](@root/src.md) · No description yet. · uses 2, used by 1

### Row 3

- [static folder `webroot`](@root/webroot.md) · Static folder: files `1 .css`. · uses 0, used by 1
- [templates `templates`](@root/templates.md) · Templates: files `8 .php`. · uses 1, used by 1
