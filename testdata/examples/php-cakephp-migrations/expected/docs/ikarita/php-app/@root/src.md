---
type: Part
title: "folder src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [CakePHP app `choir`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/Application.php`](../../../../src/Application.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /` · [PHP file `src/Controller/SongsController.php`](src/+c+ontroller/+s+ongs+c+ontroller~2ephp.md) · [`src/Controller/SongsController.php:10`](../../../../src/Controller/SongsController.php#L10)
- REST `ANY /concerts/{id}` · [PHP file `src/Controller/ConcertsController.php`](src/+c+ontroller/+c+oncerts+c+ontroller~2ephp.md) · [`src/Controller/ConcertsController.php:10`](../../../../src/Controller/ConcertsController.php#L10)
- REST `ANY /concerts/{id}/cancel` · [PHP file `src/Controller/ConcertsController.php`](src/+c+ontroller/+c+oncerts+c+ontroller~2ephp.md) · [`src/Controller/ConcertsController.php:16`](../../../../src/Controller/ConcertsController.php#L16)
- Page `Concerts/view.php` · [PHP file `src/Controller/ConcertsController.php`](src/+c+ontroller/+c+oncerts+c+ontroller~2ephp.md) · [`templates/Concerts/view.php`](../../../../templates/Concerts/view.php)
- Page `Songs/index.php` · [PHP file `src/Controller/SongsController.php`](src/+c+ontroller/+s+ongs+c+ontroller~2ephp.md) · [`templates/Songs/index.php`](../../../../templates/Songs/index.php)

## Uses

- [MySQL database `MySQL`](../../data-store/database-mysql.md) · exact · 2 relations of parts inside · [`src/Model/Table/ConcertsTable.php:5`](../../../../src/Model/Table/ConcertsTable.php#L5)
- [templates `templates`](templates.md) · exact · 2 relations of parts inside · [`src/Controller/ConcertsController.php:10`](../../../../src/Controller/ConcertsController.php#L10)

## Used by

- [settings `config`](config.md) · exact · 2 relations of parts inside · [`config/routes.php:8`](../../../../config/routes.php#L8)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src["folder src"]:::this
  php_app___Aroot__templates["templates templates"]
  php_app___Aroot__config --> php_app___Aroot__src
  php_app___Aroot__src --> data_store__database_mysql
  php_app___Aroot__src --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 3 related parts outside and 4 relations.

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  subgraph php_app___Aroot__src ["folder src"]
    php_app___Aroot__src___Pa_Ppplication_T2ephp["PHP file Application.php"]
    php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]
    php_app___Aroot__src___Pm_Podel["folder Model"]
  end
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller --> php_app___Aroot__templates
  php_app___Aroot__src___Pm_Podel --> data_store__database_mysql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Application.php`](src/+a+pplication~2ephp.md) · No description yet. · uses 0, used by 0
- [CakePHP controllers `src/Controller`](src/+c+ontroller.md) · No description yet. · uses 2, used by 1

### Row 2

- [folder `src/Model`](src/+m+odel.md) · No description yet. · uses 1, used by 1
