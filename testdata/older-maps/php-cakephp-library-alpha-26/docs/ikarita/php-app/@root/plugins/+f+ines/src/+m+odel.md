---
type: Part
title: "folder plugins/Fines/src/Model"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [CakePHP app `.`](../../../../@root.md) › [CakePHP plugins `plugins`](../../../plugins.md) › [folder `plugins/Fines`](../../+f+ines.md) › [folder `plugins/Fines/src`](../src.md) › folder `plugins/Fines/src/Model`

# folder `plugins/Fines/src/Model`

- Kind: folder
- Code: [`plugins/Fines/src/Model/Table/FinesTable.php`](../../../../../../../plugins/Fines/src/Model/Table/FinesTable.php)

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit ee6c927.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../../data-store/database-mysql.md) · exact · 1 relation of a part inside · [`plugins/Fines/src/Model/Table/FinesTable.php:5`](../../../../../../../plugins/Fines/src/Model/Table/FinesTable.php#L5)

## Used by

- [folder `src`](../../../src.md) · approximate · 1 relation of a part inside · [`src/Model/Table/BooksTable.php:16`](../../../../../../../src/Model/Table/BooksTable.php#L16)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__plugins___Pf_Pines__src___Pm_Podel["folder Model"]:::this
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__plugins___Pf_Pines__src___Pm_Podel --> data_store__database_mysql
  php_app___Aroot__src -.-> php_app___Aroot__plugins___Pf_Pines__src___Pm_Podel
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src["folder src"]:::outside
  subgraph php_app___Aroot__plugins___Pf_Pines__src___Pm_Podel ["folder Model"]
    php_app___Aroot__plugins___Pf_Pines__src___Pm_Podel___Pt_Pable["folder Table"]
  end
  php_app___Aroot__plugins___Pf_Pines__src___Pm_Podel___Pt_Pable --> data_store__database_mysql
  php_app___Aroot__src -.-> php_app___Aroot__plugins___Pf_Pines__src___Pm_Podel___Pt_Pable
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `plugins/Fines/src/Model/Table`](+m+odel/+t+able.md) · Text of this part for the test. · uses 1, used by 1
