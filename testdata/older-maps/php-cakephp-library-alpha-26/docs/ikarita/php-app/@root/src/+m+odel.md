---
type: Part
title: "folder src/Model"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `.`](../../@root.md) › [folder `src`](../src.md) › folder `src/Model`

# folder `src/Model`

- Kind: folder
- Code: [`src/Model/Entity/Book.php`](../../../../../src/Model/Entity/Book.php)

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit ee6c927.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../data-store/database-mysql.md) · exact · 4 relations of parts inside · [`src/Model/Entity/Book.php:5`](../../../../../src/Model/Entity/Book.php#L5)
- [CakePHP plugins `plugins`](../plugins.md) · approximate · 1 relation of a part inside · [`src/Model/Table/BooksTable.php:16`](../../../../../src/Model/Table/BooksTable.php#L16)

## Used by

- [CakePHP plugins `plugins`](../plugins.md) · approximate · 1 relation of a part inside · [`plugins/Fines/src/Controller/FinesController.php:14`](../../../../../plugins/Fines/src/Controller/FinesController.php#L14)
- [CakePHP controllers `src/Controller`](+c+ontroller.md) · approximate · 2 relations of parts inside · [`src/Controller/BooksController.php:14`](../../../../../src/Controller/BooksController.php#L14)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__plugins["CakePHP plugins plugins"]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]
  php_app___Aroot__src___Pm_Podel["folder Model"]:::this
  php_app___Aroot__plugins -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pm_Podel --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel -.-> php_app___Aroot__plugins
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 3 related parts outside and 5 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__plugins["CakePHP plugins plugins"]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  subgraph php_app___Aroot__src___Pm_Podel ["folder Model"]
    php_app___Aroot__src___Pm_Podel___Pe_Pntity["CakePHP entities Entity"]
    php_app___Aroot__src___Pm_Podel___Pt_Pable["CakePHP tables Table"]
  end
  php_app___Aroot__plugins -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable
  php_app___Aroot__src___Pm_Podel___Pe_Pntity --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable -.-> php_app___Aroot__plugins
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [CakePHP entities `src/Model/Entity`](+m+odel/+e+ntity.md) · Text of this part for the test. · uses 1, used by 0
- [CakePHP tables `src/Model/Table`](+m+odel/+t+able.md) · Text of this part for the test. · uses 2, used by 2
