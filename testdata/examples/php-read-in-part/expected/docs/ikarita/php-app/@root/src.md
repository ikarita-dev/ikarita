---
type: Part
title: "folder src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Composer package `acme/parts`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/Clean.php`](../../../../src/Clean.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 4 parts inside, 0 related parts outside and 3 relations.

```mermaid
flowchart TB
  subgraph php_app___Aroot__src ["folder src"]
    php_app___Aroot__src___Pc_Plean_T2ephp["PHP file Clean.php"]
    php_app___Aroot__src___Pl_Pist_Pa_Prgument_T2ephp["PHP file ListArgument.php"]
    php_app___Aroot__src___Pm_Pethod_Pe_Prror_T2ephp["PHP file MethodError.php"]
    php_app___Aroot__src___Pt_Pop_Pe_Prror_T2ephp["PHP file TopError.php"]
  end
  php_app___Aroot__src___Pl_Pist_Pa_Prgument_T2ephp --> php_app___Aroot__src___Pc_Plean_T2ephp
  php_app___Aroot__src___Pl_Pist_Pa_Prgument_T2ephp --> php_app___Aroot__src___Pm_Pethod_Pe_Prror_T2ephp
  php_app___Aroot__src___Pm_Pethod_Pe_Prror_T2ephp --> php_app___Aroot__src___Pc_Plean_T2ephp
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/ListArgument.php`](src/+l+ist+a+rgument~2ephp.md) · Calls a method with the named argument `list`, which PHP accepts: the map reads the whole file. · uses 2, used by 0
- [PHP file `src/TopError.php`](src/+t+op+e+rror~2ephp.md) · No description yet. · uses 0, used by 0

### Row 2

- [PHP file `src/Clean.php`](src/+c+lean~2ephp.md) · A file with no error: the other files name it. · uses 0, used by 2
- [PHP file `src/MethodError.php`](src/+m+ethod+e+rror~2ephp.md) · Has an error in one method: only that statement is hidden. · uses 1, used by 1
