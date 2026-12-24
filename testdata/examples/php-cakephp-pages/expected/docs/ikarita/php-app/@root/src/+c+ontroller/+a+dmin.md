---
type: Part
title: "folder src/Controller/Admin"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `reading-room`](../../../@root.md) › [folder `src`](../../src.md) › [CakePHP controllers `src/Controller`](../+c+ontroller.md) › folder `src/Controller/Admin`

# folder `src/Controller/Admin`

- Kind: folder
- Code: [`src/Controller/Admin/ReportsController.php`](../../../../../../src/Controller/Admin/ReportsController.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /admin/reports` · [PHP file `src/Controller/Admin/ReportsController.php`](+a+dmin/+r+eports+c+ontroller~2ephp.md) · [`src/Controller/Admin/ReportsController.php:12`](../../../../../../src/Controller/Admin/ReportsController.php#L12)
- Page `Admin/Reports/index.php` · [PHP file `src/Controller/Admin/ReportsController.php`](+a+dmin/+r+eports+c+ontroller~2ephp.md) · [`templates/Admin/Reports/index.php`](../../../../../../templates/Admin/Reports/index.php)

## Uses

- [folder `src/Model`](../+m+odel.md) · approximate · 1 relation of a part inside · [`src/Controller/Admin/ReportsController.php:14`](../../../../../../src/Controller/Admin/ReportsController.php#L14)
- [templates `templates`](../../templates.md) · exact · 1 relation of a part inside · [`src/Controller/Admin/ReportsController.php:12`](../../../../../../src/Controller/Admin/ReportsController.php#L12)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:17`](../../../../../../config/routes.php#L17)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin["folder Admin"]:::this
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  subgraph php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin ["folder Admin"]
    php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pr_Peports_Pc_Pontroller_T2ephp["PHP file ReportsController.php"]
  end
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pr_Peports_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pr_Peports_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pr_Peports_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Controller/Admin/ReportsController.php`](+a+dmin/+r+eports+c+ontroller~2ephp.md) · Shows the numbers of the month to the staff. · uses 2, used by 1
