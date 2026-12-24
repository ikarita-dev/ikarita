---
type: Part
title: "folder plugins/Fines/src/Controller"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [CakePHP app `.`](../../../../@root.md) › [CakePHP plugins `plugins`](../../../plugins.md) › [folder `plugins/Fines`](../../+f+ines.md) › [folder `plugins/Fines/src`](../src.md) › folder `plugins/Fines/src/Controller`

# folder `plugins/Fines/src/Controller`

- Kind: folder
- Code: [`plugins/Fines/src/Controller/FinesController.php`](../../../../../../../plugins/Fines/src/Controller/FinesController.php)

## What it does

No description yet.

## Entry points and pages

- Page `Fines/index.php` · [PHP file `plugins/Fines/src/Controller/FinesController.php`](+c+ontroller/+f+ines+c+ontroller~2ephp.md) · [`plugins/Fines/templates/Fines/index.php`](../../../../../../../plugins/Fines/templates/Fines/index.php)

## Uses

- [folder `src`](../../../src.md) · approximate · 1 relation of a part inside · [`plugins/Fines/src/Controller/FinesController.php:14`](../../../../../../../plugins/Fines/src/Controller/FinesController.php#L14)
- [templates `plugins/Fines/templates`](../templates.md) · exact · 1 relation of a part inside · [`plugins/Fines/src/Controller/FinesController.php:12`](../../../../../../../plugins/Fines/src/Controller/FinesController.php#L12)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__plugins___Pf_Pines__src___Pc_Pontroller["folder Controller"]:::this
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__plugins___Pf_Pines__templates["templates templates"]:::outside
  php_app___Aroot__plugins___Pf_Pines__src___Pc_Pontroller -.-> php_app___Aroot__src
  php_app___Aroot__plugins___Pf_Pines__src___Pc_Pontroller --> php_app___Aroot__plugins___Pf_Pines__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__plugins___Pf_Pines__templates["templates templates"]:::outside
  subgraph php_app___Aroot__plugins___Pf_Pines__src___Pc_Pontroller ["folder Controller"]
    php_app___Aroot__plugins___Pf_Pines__src___Pc_Pontroller___Pf_Pines_Pc_Pontroller_T2ephp["PHP file FinesController.php"]
  end
  php_app___Aroot__plugins___Pf_Pines__src___Pc_Pontroller___Pf_Pines_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src
  php_app___Aroot__plugins___Pf_Pines__src___Pc_Pontroller___Pf_Pines_Pc_Pontroller_T2ephp --> php_app___Aroot__plugins___Pf_Pines__templates
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `plugins/Fines/src/Controller/FinesController.php`](+c+ontroller/+f+ines+c+ontroller~2ephp.md) · Shows the fines of a reader. · uses 2, used by 0
