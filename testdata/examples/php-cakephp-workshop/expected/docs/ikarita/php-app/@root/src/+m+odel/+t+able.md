---
type: Part
title: "CakePHP tables src/Model/Table"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `bike-workshop`](../../../@root.md) › [folder `src`](../../src.md) › [folder `src/Model`](../+m+odel.md) › CakePHP tables `src/Model/Table`

# CakePHP tables `src/Model/Table`

- Kind: CakePHP tables
- Code: [`src/Model/Table/BikesTable.php`](../../../../../../src/Model/Table/BikesTable.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../data-store/database-mysql.md) · exact · 4 relations of parts inside · [`src/Model/Table/BikesTable.php:5`](../../../../../../src/Model/Table/BikesTable.php#L5)

## Used by

- [CakePHP controllers `src/Controller`](../+c+ontroller.md) · approximate · 3 relations of parts inside · [`src/Controller/AppController.php:11`](../../../../../../src/Controller/AppController.php#L11)
- [folder `src/Service`](../+s+ervice.md) · approximate · 1 relation of a part inside · [`src/Service/RepairClose.php:17`](../../../../../../src/Service/RepairClose.php#L17)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable["CakePHP tables Table"]:::this
  php_app___Aroot__src___Ps_Pervice["folder Service"]:::outside
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable
  php_app___Aroot__src___Pm_Podel___Pt_Pable --> data_store__database_mysql
  php_app___Aroot__src___Ps_Pervice -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 5 parts inside, 3 related parts outside and 12 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  php_app___Aroot__src___Ps_Pervice["folder Service"]:::outside
  subgraph php_app___Aroot__src___Pm_Podel___Pt_Pable ["CakePHP tables Table"]
    php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pikes_Pt_Pable_T2ephp["PHP file BikesTable.php"]
    php_app___Aroot__src___Pm_Podel___Pt_Pable___Pm_Pembers_Pt_Pable_T2ephp["PHP file MembersTable.php"]
    php_app___Aroot__src___Pm_Podel___Pt_Pable___Pp_Parts_Pt_Pable_T2ephp["PHP file PartsTable.php"]
    php_app___Aroot__src___Pm_Podel___Pt_Pable___Pr_Pepairs_Pt_Pable_T2ephp["PHP file RepairsTable.php"]
    php_app___Aroot__src___Pm_Podel___Pt_Pable___Ps_Pearch_Pt_Prait_T2ephp["PHP file SearchTrait.php"]
  end
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pikes_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pikes_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pm_Pembers_Pt_Pable_T2ephp
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pikes_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pr_Pepairs_Pt_Pable_T2ephp
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pikes_Pt_Pable_T2ephp --> php_app___Aroot__src___Pm_Podel___Pt_Pable___Ps_Pearch_Pt_Prait_T2ephp
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pm_Pembers_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pm_Pembers_Pt_Pable_T2ephp --> php_app___Aroot__src___Pm_Podel___Pt_Pable___Ps_Pearch_Pt_Prait_T2ephp
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pp_Parts_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pr_Pepairs_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pikes_Pt_Pable_T2ephp
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pm_Pembers_Pt_Pable_T2ephp
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pr_Pepairs_Pt_Pable_T2ephp
  php_app___Aroot__src___Ps_Pervice -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pr_Pepairs_Pt_Pable_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Model/Table/BikesTable.php`](+t+able/+b+ikes+t+able~2ephp.md) · The bikes that the workshop knows. · uses 4, used by 1
- [PHP file `src/Model/Table/PartsTable.php`](+t+able/+p+arts+t+able~2ephp.md) · The parts that a repair used. · uses 1, used by 0

### Row 2

- [PHP file `src/Model/Table/MembersTable.php`](+t+able/+m+embers+t+able~2ephp.md) · The people who own a bike. · uses 2, used by 2
- [PHP file `src/Model/Table/RepairsTable.php`](+t+able/+r+epairs+t+able~2ephp.md) · The repairs, open and closed. · uses 1, used by 3
- [PHP file `src/Model/Table/SearchTrait.php`](+t+able/+s+earch+t+rait~2ephp.md) · No description yet. · uses 0, used by 2
