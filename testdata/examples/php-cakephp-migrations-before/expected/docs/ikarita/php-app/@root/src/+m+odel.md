---
type: Part
title: "folder src/Model"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `choir`](../../@root.md) › [folder `src`](../src.md) › folder `src/Model`

# folder `src/Model`

- Kind: folder
- Code: [`src/Model/Table/ConcertsTable.php`](../../../../../src/Model/Table/ConcertsTable.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../data-store/database-mysql.md) · exact · 2 relations of parts inside · [`src/Model/Table/ConcertsTable.php:5`](../../../../../src/Model/Table/ConcertsTable.php#L5)

## Used by

- [CakePHP controllers `src/Controller`](+c+ontroller.md) · approximate · 2 relations of parts inside · [`src/Controller/ConcertsController.php:12`](../../../../../src/Controller/ConcertsController.php#L12)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]
  php_app___Aroot__src___Pm_Podel["folder Model"]:::this
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pm_Podel --> data_store__database_mysql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  subgraph php_app___Aroot__src___Pm_Podel ["folder Model"]
    php_app___Aroot__src___Pm_Podel___Pt_Pable["CakePHP tables Table"]
  end
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable
  php_app___Aroot__src___Pm_Podel___Pt_Pable --> data_store__database_mysql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [CakePHP tables `src/Model/Table`](+m+odel/+t+able.md) · No description yet. · uses 1, used by 1
