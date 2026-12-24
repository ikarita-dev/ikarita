---
type: Part
title: "folder src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [CakePHP app `.`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/Application.php`](../../../../src/Application.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /Books` · [PHP file `src/Controller/BooksController.php`](src/+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`src/Controller/BooksController.php:12`](../../../../src/Controller/BooksController.php#L12)
- Page `Books/index.php` · [PHP file `src/Controller/BooksController.php`](src/+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`templates/Books/index.php`](../../../../templates/Books/index.php)

## Uses

- [MySQL database `MySQL`](../../data-store/database-mysql.md) · exact · 4 relations of parts inside · [`src/Model/Entity/Book.php:5`](../../../../src/Model/Entity/Book.php#L5)
- [CakePHP plugins `plugins`](plugins.md) · approximate · 1 relation of a part inside · [`src/Model/Table/BooksTable.php:16`](../../../../src/Model/Table/BooksTable.php#L16)
- [templates `templates`](templates.md) · exact · 1 relation of a part inside · [`src/Controller/BooksController.php:12`](../../../../src/Controller/BooksController.php#L12)

## Used by

- [settings `config`](config.md) · exact · 1 relation of a part inside · [`config/routes.php:7`](../../../../config/routes.php#L7)
- [CakePHP plugins `plugins`](plugins.md) · approximate · 1 relation of a part inside · [`plugins/Fines/src/Controller/FinesController.php:14`](../../../../plugins/Fines/src/Controller/FinesController.php#L14)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__plugins["CakePHP plugins plugins"]
  php_app___Aroot__src["folder src"]:::this
  php_app___Aroot__templates["templates templates"]
  php_app___Aroot__config --> php_app___Aroot__src
  php_app___Aroot__plugins -.-> php_app___Aroot__src
  php_app___Aroot__src --> data_store__database_mysql
  php_app___Aroot__src -.-> php_app___Aroot__plugins
  php_app___Aroot__src --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 4 related parts outside and 6 relations.

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__plugins["CakePHP plugins plugins"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  subgraph php_app___Aroot__src ["folder src"]
    php_app___Aroot__src___Pa_Ppplication_T2ephp["PHP file Application.php"]
    php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]
    php_app___Aroot__src___Pm_Podel["folder Model"]
  end
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller
  php_app___Aroot__plugins -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller --> php_app___Aroot__templates
  php_app___Aroot__src___Pm_Podel --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel -.-> php_app___Aroot__plugins
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Application.php`](src/+a+pplication~2ephp.md) · Application setup class. · uses 0, used by 0
- [CakePHP controllers `src/Controller`](src/+c+ontroller.md) · No description yet. · uses 2, used by 1

### Row 2

- [folder `src/Model`](src/+m+odel.md) · No description yet. · uses 2, used by 2
