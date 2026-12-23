---
type: Part
title: "folder src/Task"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Symfony app `bikes`](../../@root.md) › [folder `src`](../src.md) › folder `src/Task`

# folder `src/Task`

- Kind: folder
- Code: [`src/Task/Cleaner.php`](../../../../../src/Task/Cleaner.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Symfony schedule `Cleaner::clean`](../../../job/symfony-schedule-+c+leaner~3a~3aclean.md) · exact · 1 relation of a part inside · [`src/Task/Cleaner.php:9`](../../../../../src/Task/Cleaner.php#L9)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src___Pt_Pask["folder Task"]:::this
  job__symfony_schedule__Pc_Pleaner_T3a_T3aclean>"Symfony schedule Cleaner::clean"]:::outside
  job__symfony_schedule__Pc_Pleaner_T3a_T3aclean --> php_app___Aroot__src___Pt_Pask
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  job__symfony_schedule__Pc_Pleaner_T3a_T3aclean>"Symfony schedule Cleaner::clean"]:::outside
  subgraph php_app___Aroot__src___Pt_Pask ["folder Task"]
    php_app___Aroot__src___Pt_Pask___Pc_Pleaner_T2ephp["PHP file Cleaner.php"]
  end
  job__symfony_schedule__Pc_Pleaner_T3a_T3aclean --> php_app___Aroot__src___Pt_Pask___Pc_Pleaner_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Task/Cleaner.php`](+t+ask/+c+leaner~2ephp.md) · No description yet. · uses 0, used by 1
