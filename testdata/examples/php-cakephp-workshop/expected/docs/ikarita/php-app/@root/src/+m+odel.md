---
type: Part
title: "folder src/Model"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `bike-workshop`](../../@root.md) › [folder `src`](../src.md) › folder `src/Model`

# folder `src/Model`

- Kind: folder
- Code: [`src/Model/Table/BikesTable.php`](../../../../../src/Model/Table/BikesTable.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../data-store/database-mysql.md) · exact · 4 relations of parts inside · [`src/Model/Table/BikesTable.php:5`](../../../../../src/Model/Table/BikesTable.php#L5)

## Used by

- [CakePHP controllers `src/Controller`](+c+ontroller.md) · approximate · 3 relations of parts inside · [`src/Controller/AppController.php:11`](../../../../../src/Controller/AppController.php#L11)
- [folder `src/Service`](+s+ervice.md) · approximate · 1 relation of a part inside · [`src/Service/RepairClose.php:17`](../../../../../src/Service/RepairClose.php#L17)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]
  php_app___Aroot__src___Pm_Podel["folder Model"]:::this
  php_app___Aroot__src___Ps_Pervice["folder Service"]
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pm_Podel --> data_store__database_mysql
  php_app___Aroot__src___Ps_Pervice -.-> php_app___Aroot__src___Pm_Podel
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  php_app___Aroot__src___Ps_Pervice["folder Service"]:::outside
  subgraph php_app___Aroot__src___Pm_Podel ["folder Model"]
    php_app___Aroot__src___Pm_Podel___Pt_Pable["CakePHP tables Table"]
  end
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable
  php_app___Aroot__src___Pm_Podel___Pt_Pable --> data_store__database_mysql
  php_app___Aroot__src___Ps_Pervice -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [CakePHP tables `src/Model/Table`](+m+odel/+t+able.md) · No description yet. · uses 1, used by 2
