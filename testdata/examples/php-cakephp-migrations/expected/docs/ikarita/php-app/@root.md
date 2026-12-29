---
type: Part
title: "CakePHP app choir"
description: "A choir: its songs and its concerts."
x-ikarita-format: "1"
---

[Map](../README.md) › CakePHP app `choir`

# CakePHP app `choir`

- Kind: CakePHP app
- Output: website
- Code: [`composer.json`](../../../composer.json)
- Tags: `cakephp/cakephp`

## What it does

The `description` in `composer.json`: A choir: its songs and its concerts.

Not on the map: 2 scripts.

## Entry points and pages

- REST `ANY /` · [PHP file `src/Controller/SongsController.php`](@root/src/+c+ontroller/+s+ongs+c+ontroller~2ephp.md) · [`src/Controller/SongsController.php:10`](../../../src/Controller/SongsController.php#L10)
- REST `ANY /concerts/{id}` · [PHP file `src/Controller/ConcertsController.php`](@root/src/+c+ontroller/+c+oncerts+c+ontroller~2ephp.md) · [`src/Controller/ConcertsController.php:10`](../../../src/Controller/ConcertsController.php#L10)
- REST `ANY /concerts/{id}/cancel` · [PHP file `src/Controller/ConcertsController.php`](@root/src/+c+ontroller/+c+oncerts+c+ontroller~2ephp.md) · [`src/Controller/ConcertsController.php:16`](../../../src/Controller/ConcertsController.php#L16)
- Page `Concerts/view.php` · [PHP file `src/Controller/ConcertsController.php`](@root/src/+c+ontroller/+c+oncerts+c+ontroller~2ephp.md) · [`templates/Concerts/view.php`](../../../templates/Concerts/view.php)
- Page `Songs/index.php` · [PHP file `src/Controller/SongsController.php`](@root/src/+c+ontroller/+s+ongs+c+ontroller~2ephp.md) · [`templates/Songs/index.php`](../../../templates/Songs/index.php)

## Uses

- [MySQL database `MySQL`](../data-store/database-mysql.md) · exact · 2 relations of parts inside · [`src/Model/Table/ConcertsTable.php:5`](../../../src/Model/Table/ConcertsTable.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]
  php_app___Aroot("CakePHP app choir · website"):::this
  php_app___Aroot --> data_store__database_mysql
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  subgraph php_app___Aroot ["CakePHP app choir · website"]
    php_app___Aroot__config["settings config"]
    php_app___Aroot__src["folder src"]
    php_app___Aroot__templates["templates templates"]
  end
  php_app___Aroot__config --> php_app___Aroot__src
  php_app___Aroot__src --> data_store__database_mysql
  php_app___Aroot__src --> php_app___Aroot__templates
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `1 .php`. · uses 1, used by 0

### Row 2

- [folder `src`](@root/src.md) · No description yet. · uses 2, used by 1
- [templates `templates`](@root/templates.md) · Templates: files `2 .php`. · uses 0, used by 1
