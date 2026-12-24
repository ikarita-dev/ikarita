---
type: Part
title: "CakePHP app ."
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../README.md) › CakePHP app `.`

# CakePHP app `.`

- Kind: CakePHP app
- Output: website
- Code: [`composer.json`](../../../composer.json)
- Tags: `cakephp/cakephp`

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit ee6c927.

Not on the map: 1 script, 3 configuration files.

## Entry points and pages

- REST `ANY /Books` · [PHP file `src/Controller/BooksController.php`](@root/src/+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`src/Controller/BooksController.php:12`](../../../src/Controller/BooksController.php#L12)
- Page `Books/index.php` · [PHP file `src/Controller/BooksController.php`](@root/src/+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`templates/Books/index.php`](../../../templates/Books/index.php)
- Page `Fines/index.php` · [PHP file `plugins/Fines/src/Controller/FinesController.php`](@root/plugins/+f+ines/src/+c+ontroller/+f+ines+c+ontroller~2ephp.md) · [`plugins/Fines/templates/Fines/index.php`](../../../plugins/Fines/templates/Fines/index.php)

## Uses

- [MySQL database `MySQL`](../data-store/database-mysql.md) · exact · 5 relations of parts inside · [`plugins/Fines/src/Model/Table/FinesTable.php:5`](../../../plugins/Fines/src/Model/Table/FinesTable.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]
  php_app___Aroot("CakePHP app . · website"):::this
  php_app___Aroot --> data_store__database_mysql
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 4 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  subgraph php_app___Aroot ["CakePHP app . · website"]
    php_app___Aroot__plugins["CakePHP plugins plugins"]
    php_app___Aroot__src["folder src"]
    php_app___Aroot__webroot["static folder webroot"]
  end
  php_app___Aroot__plugins --> data_store__database_mysql
  php_app___Aroot__plugins -.-> php_app___Aroot__src
  php_app___Aroot__src --> data_store__database_mysql
  php_app___Aroot__src -.-> php_app___Aroot__plugins
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [CakePHP plugins `plugins`](@root/plugins.md) · Text of this part for the test. · uses 2, used by 1
- [static folder `webroot`](@root/webroot.md) · Static folder: files `1 .css`. · uses 0, used by 0

### Row 2

- [folder `src`](@root/src.md) · Text of this part for the test. · uses 2, used by 1
