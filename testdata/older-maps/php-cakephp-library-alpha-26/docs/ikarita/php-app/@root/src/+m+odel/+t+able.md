---
type: Part
title: "CakePHP tables src/Model/Table"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `.`](../../../@root.md) › [folder `src`](../../src.md) › [folder `src/Model`](../+m+odel.md) › CakePHP tables `src/Model/Table`

# CakePHP tables `src/Model/Table`

- Kind: CakePHP tables
- Code: [`src/Model/Table/AuthorsTable.php`](../../../../../../src/Model/Table/AuthorsTable.php)

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit ee6c927.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../data-store/database-mysql.md) · exact · 3 relations of parts inside · [`src/Model/Table/AuthorsTable.php:5`](../../../../../../src/Model/Table/AuthorsTable.php#L5)
- [CakePHP plugins `plugins`](../../plugins.md) · approximate · 1 relation of a part inside · [`src/Model/Table/BooksTable.php:16`](../../../../../../src/Model/Table/BooksTable.php#L16)

## Used by

- [CakePHP plugins `plugins`](../../plugins.md) · approximate · 1 relation of a part inside · [`plugins/Fines/src/Controller/FinesController.php:14`](../../../../../../plugins/Fines/src/Controller/FinesController.php#L14)
- [CakePHP controllers `src/Controller`](../+c+ontroller.md) · approximate · 2 relations of parts inside · [`src/Controller/BooksController.php:14`](../../../../../../src/Controller/BooksController.php#L14)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__plugins["CakePHP plugins plugins"]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable["CakePHP tables Table"]:::this
  php_app___Aroot__plugins -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable
  php_app___Aroot__src___Pm_Podel___Pt_Pable --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable -.-> php_app___Aroot__plugins
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 3 related parts outside and 10 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__plugins["CakePHP plugins plugins"]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  subgraph php_app___Aroot__src___Pm_Podel___Pt_Pable ["CakePHP tables Table"]
    php_app___Aroot__src___Pm_Podel___Pt_Pable___Pa_Puthors_Pt_Pable_T2ephp["PHP file AuthorsTable.php"]
    php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp["PHP file BooksTable.php"]
    php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp["PHP file LoansTable.php"]
  end
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pa_Puthors_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pa_Puthors_Pt_Pable_T2ephp
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp -.-> php_app___Aroot__plugins
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp
  php_app___Aroot__plugins -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Model/Table/BooksTable.php`](+t+able/+b+ooks+t+able~2ephp.md) · Text of this part for the test. · uses 4, used by 2

### Row 2

- [PHP file `src/Model/Table/AuthorsTable.php`](+t+able/+a+uthors+t+able~2ephp.md) · Text of this part for the test. · uses 1, used by 1
- [PHP file `src/Model/Table/LoansTable.php`](+t+able/+l+oans+t+able~2ephp.md) · Text of this part for the test. · uses 2, used by 3
