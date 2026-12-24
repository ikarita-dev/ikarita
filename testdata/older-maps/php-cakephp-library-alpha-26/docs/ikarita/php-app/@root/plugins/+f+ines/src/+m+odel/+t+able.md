---
type: Part
title: "folder plugins/Fines/src/Model/Table"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../../../../README.md) › [CakePHP app `.`](../../../../../@root.md) › [CakePHP plugins `plugins`](../../../../plugins.md) › [folder `plugins/Fines`](../../../+f+ines.md) › [folder `plugins/Fines/src`](../../src.md) › [folder `plugins/Fines/src/Model`](../+m+odel.md) › folder `plugins/Fines/src/Model/Table`

# folder `plugins/Fines/src/Model/Table`

- Kind: folder
- Code: [`plugins/Fines/src/Model/Table/FinesTable.php`](../../../../../../../../plugins/Fines/src/Model/Table/FinesTable.php)

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit ee6c927.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../../../data-store/database-mysql.md) · exact · 1 relation of a part inside · [`plugins/Fines/src/Model/Table/FinesTable.php:5`](../../../../../../../../plugins/Fines/src/Model/Table/FinesTable.php#L5)

## Used by

- [folder `src`](../../../../src.md) · approximate · 1 relation of a part inside · [`src/Model/Table/BooksTable.php:16`](../../../../../../../../src/Model/Table/BooksTable.php#L16)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__plugins___Pf_Pines__src___Pm_Podel___Pt_Pable["folder Table"]:::this
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__plugins___Pf_Pines__src___Pm_Podel___Pt_Pable --> data_store__database_mysql
  php_app___Aroot__src -.-> php_app___Aroot__plugins___Pf_Pines__src___Pm_Podel___Pt_Pable
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src["folder src"]:::outside
  subgraph php_app___Aroot__plugins___Pf_Pines__src___Pm_Podel___Pt_Pable ["folder Table"]
    php_app___Aroot__plugins___Pf_Pines__src___Pm_Podel___Pt_Pable___Pf_Pines_Pt_Pable_T2ephp["PHP file FinesTable.php"]
  end
  php_app___Aroot__plugins___Pf_Pines__src___Pm_Podel___Pt_Pable___Pf_Pines_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src -.-> php_app___Aroot__plugins___Pf_Pines__src___Pm_Podel___Pt_Pable___Pf_Pines_Pt_Pable_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `plugins/Fines/src/Model/Table/FinesTable.php`](+t+able/+f+ines+t+able~2ephp.md) · Text of this part for the test. · uses 1, used by 1
