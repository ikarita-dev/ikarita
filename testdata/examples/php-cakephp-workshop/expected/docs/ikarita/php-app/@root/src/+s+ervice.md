---
type: Part
title: "folder src/Service"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `bike-workshop`](../../@root.md) › [folder `src`](../src.md) › folder `src/Service`

# folder `src/Service`

- Kind: folder
- Code: [`src/Service/RepairClose.php`](../../../../../src/Service/RepairClose.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../data-store/database-mysql.md) · exact · 1 relation of a part inside · [`src/Service/RepairClose.php:5`](../../../../../src/Service/RepairClose.php#L5)
- [folder `src/Model`](+m+odel.md) · approximate · 1 relation of a part inside · [`src/Service/RepairClose.php:17`](../../../../../src/Service/RepairClose.php#L17)

## Used by

- [CakePHP controllers `src/Controller`](+c+ontroller.md) · exact · 1 relation of a part inside · [`src/Controller/RepairsController.php:5`](../../../../../src/Controller/RepairsController.php#L5)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]
  php_app___Aroot__src___Pm_Podel["folder Model"]
  php_app___Aroot__src___Ps_Pervice["folder Service"]:::this
  php_app___Aroot__src___Pc_Pontroller --> php_app___Aroot__src___Ps_Pervice
  php_app___Aroot__src___Ps_Pervice --> data_store__database_mysql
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
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  subgraph php_app___Aroot__src___Ps_Pervice ["folder Service"]
    php_app___Aroot__src___Ps_Pervice___Pr_Pepair_Pc_Plose_T2ephp["PHP file RepairClose.php"]
  end
  php_app___Aroot__src___Ps_Pervice___Pr_Pepair_Pc_Plose_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Ps_Pervice___Pr_Pepair_Pc_Plose_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller --> php_app___Aroot__src___Ps_Pervice___Pr_Pepair_Pc_Plose_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Service/RepairClose.php`](+s+ervice/+r+epair+c+lose~2ephp.md) · Closes a repair and writes its bill. · uses 2, used by 1
