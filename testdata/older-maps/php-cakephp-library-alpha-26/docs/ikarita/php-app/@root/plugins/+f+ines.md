---
type: Part
title: "folder plugins/Fines"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `.`](../../@root.md) › [CakePHP plugins `plugins`](../plugins.md) › folder `plugins/Fines`

# folder `plugins/Fines`

- Kind: folder
- Code: [`plugins/Fines/src/Controller/FinesController.php`](../../../../../plugins/Fines/src/Controller/FinesController.php)

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit ee6c927.

## Entry points and pages

- Page `Fines/index.php` · [PHP file `plugins/Fines/src/Controller/FinesController.php`](+f+ines/src/+c+ontroller/+f+ines+c+ontroller~2ephp.md) · [`plugins/Fines/templates/Fines/index.php`](../../../../../plugins/Fines/templates/Fines/index.php)

## Uses

- [MySQL database `MySQL`](../../../data-store/database-mysql.md) · exact · 1 relation of a part inside · [`plugins/Fines/src/Model/Table/FinesTable.php:5`](../../../../../plugins/Fines/src/Model/Table/FinesTable.php#L5)
- [folder `src`](../src.md) · approximate · 1 relation of a part inside · [`plugins/Fines/src/Controller/FinesController.php:14`](../../../../../plugins/Fines/src/Controller/FinesController.php#L14)

## Used by

- [folder `src`](../src.md) · approximate · 1 relation of a part inside · [`src/Model/Table/BooksTable.php:16`](../../../../../src/Model/Table/BooksTable.php#L16)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__plugins___Pf_Pines["folder Fines"]:::this
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__plugins___Pf_Pines --> data_store__database_mysql
  php_app___Aroot__plugins___Pf_Pines -.-> php_app___Aroot__src
  php_app___Aroot__src -.-> php_app___Aroot__plugins___Pf_Pines
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src["folder src"]:::outside
  subgraph php_app___Aroot__plugins___Pf_Pines ["folder Fines"]
    php_app___Aroot__plugins___Pf_Pines__src["folder src"]
  end
  php_app___Aroot__plugins___Pf_Pines__src --> data_store__database_mysql
  php_app___Aroot__plugins___Pf_Pines__src -.-> php_app___Aroot__src
  php_app___Aroot__src -.-> php_app___Aroot__plugins___Pf_Pines__src
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `plugins/Fines/src`](+f+ines/src.md) · Text of this part for the test. · uses 2, used by 1
