---
type: Part
title: "folder src/Model"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Composer package `acme/names`](../../@root.md) › [folder `src`](../src.md) › folder `src/Model`

# folder `src/Model`

- Kind: folder
- Code: [`src/Model/Customer.php`](../../../../../src/Model/Customer.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [PHP file `src/Everything.php`](+e+verything~2ephp.md) · exact · 2 relations of parts inside · [`src/Everything.php:6`](../../../../../src/Everything.php#L6)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src___Pe_Pverything_T2ephp["PHP file Everything.php"]
  php_app___Aroot__src___Pm_Podel["folder Model"]:::this
  php_app___Aroot__src___Pe_Pverything_T2ephp --> php_app___Aroot__src___Pm_Podel
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__src___Pe_Pverything_T2ephp["PHP file Everything.php"]:::outside
  subgraph php_app___Aroot__src___Pm_Podel ["folder Model"]
    php_app___Aroot__src___Pm_Podel___Pc_Pustomer_T2ephp["PHP file Customer.php"]
    php_app___Aroot__src___Pm_Podel___Po_Prder_T2ephp["PHP file Order.php"]
  end
  php_app___Aroot__src___Pe_Pverything_T2ephp --> php_app___Aroot__src___Pm_Podel___Pc_Pustomer_T2ephp
  php_app___Aroot__src___Pe_Pverything_T2ephp --> php_app___Aroot__src___Pm_Podel___Po_Prder_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Model/Customer.php`](+m+odel/+c+ustomer~2ephp.md) · Another class of the same group. · uses 0, used by 1
- [PHP file `src/Model/Order.php`](+m+odel/+o+rder~2ephp.md) · A class of a group in a use line. · uses 0, used by 1
