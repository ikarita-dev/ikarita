---
type: Part
title: "folder plugins/Fines/src"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `.`](../../../@root.md) › [CakePHP plugins `plugins`](../../plugins.md) › [folder `plugins/Fines`](../+f+ines.md) › folder `plugins/Fines/src`

# folder `plugins/Fines/src`

- Kind: folder
- Code: [`plugins/Fines/src/Controller/FinesController.php`](../../../../../../plugins/Fines/src/Controller/FinesController.php)

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit ee6c927.

## Entry points and pages

- Page `Fines/index.php` · [PHP file `plugins/Fines/src/Controller/FinesController.php`](src/+c+ontroller/+f+ines+c+ontroller~2ephp.md) · [`plugins/Fines/templates/Fines/index.php`](../../../../../../plugins/Fines/templates/Fines/index.php)

## Uses

- [MySQL database `MySQL`](../../../../data-store/database-mysql.md) · exact · 1 relation of a part inside · [`plugins/Fines/src/Model/Table/FinesTable.php:5`](../../../../../../plugins/Fines/src/Model/Table/FinesTable.php#L5)
- [folder `src`](../../src.md) · approximate · 1 relation of a part inside · [`plugins/Fines/src/Controller/FinesController.php:14`](../../../../../../plugins/Fines/src/Controller/FinesController.php#L14)

## Used by

- [folder `src`](../../src.md) · approximate · 1 relation of a part inside · [`src/Model/Table/BooksTable.php:16`](../../../../../../src/Model/Table/BooksTable.php#L16)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__plugins___Pf_Pines__src["folder src"]:::this
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__plugins___Pf_Pines__src --> data_store__database_mysql
  php_app___Aroot__plugins___Pf_Pines__src -.-> php_app___Aroot__src
  php_app___Aroot__src -.-> php_app___Aroot__plugins___Pf_Pines__src
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src["folder src"]:::outside
  subgraph php_app___Aroot__plugins___Pf_Pines__src ["folder src"]
    php_app___Aroot__plugins___Pf_Pines__src___Pc_Pontroller["folder Controller"]
    php_app___Aroot__plugins___Pf_Pines__src___Pm_Podel["folder Model"]
  end
  php_app___Aroot__plugins___Pf_Pines__src___Pc_Pontroller -.-> php_app___Aroot__src
  php_app___Aroot__plugins___Pf_Pines__src___Pm_Podel --> data_store__database_mysql
  php_app___Aroot__src -.-> php_app___Aroot__plugins___Pf_Pines__src___Pm_Podel
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `plugins/Fines/src/Controller`](src/+c+ontroller.md) · Text of this part for the test. · uses 1, used by 0
- [folder `plugins/Fines/src/Model`](src/+m+odel.md) · Text of this part for the test. · uses 1, used by 1
