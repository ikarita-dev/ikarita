---
type: Part
title: "CakePHP controllers src/Controller"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `reading-room`](../../@root.md) › [folder `src`](../src.md) › CakePHP controllers `src/Controller`

# CakePHP controllers `src/Controller`

- Kind: CakePHP controllers
- Code: [`src/Controller/Admin/ReportsController.php`](../../../../../src/Controller/Admin/ReportsController.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /` · [PHP file `src/Controller/BooksController.php`](+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`src/Controller/BooksController.php:21`](../../../../../src/Controller/BooksController.php#L21)
- REST `ANY /admin/reports` · [PHP file `src/Controller/Admin/ReportsController.php`](+c+ontroller/+a+dmin/+r+eports+c+ontroller~2ephp.md) · [`src/Controller/Admin/ReportsController.php:12`](../../../../../src/Controller/Admin/ReportsController.php#L12)
- REST `ANY /books` · [PHP file `src/Controller/BooksController.php`](+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`src/Controller/BooksController.php:21`](../../../../../src/Controller/BooksController.php#L21)
- REST `ANY /books/{id}` · [PHP file `src/Controller/BooksController.php`](+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`src/Controller/BooksController.php:26`](../../../../../src/Controller/BooksController.php#L26)
- REST `ANY /books/{id}/label` · [PHP file `src/Controller/BooksController.php`](+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`src/Controller/BooksController.php:38`](../../../../../src/Controller/BooksController.php#L38)
- REST `ANY /books/{id}/lend` · [PHP file `src/Controller/BooksController.php`](+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`src/Controller/BooksController.php:32`](../../../../../src/Controller/BooksController.php#L32)
- REST `ANY /members` · [PHP file `src/Controller/MembersController.php`](+c+ontroller/+m+embers+c+ontroller~2ephp.md) · [`src/Controller/MembersController.php:10`](../../../../../src/Controller/MembersController.php#L10)
- REST `ANY /members/{id}` · [PHP file `src/Controller/MembersController.php`](+c+ontroller/+m+embers+c+ontroller~2ephp.md) · [`src/Controller/MembersController.php:15`](../../../../../src/Controller/MembersController.php#L15)
- REST `ANY /notes` · [PHP file `src/Controller/NotesController.php`](+c+ontroller/+n+otes+c+ontroller~2ephp.md) · [`src/Controller/NotesController.php:10`](../../../../../src/Controller/NotesController.php#L10)
- Page `Admin/Reports/index.php` · [PHP file `src/Controller/Admin/ReportsController.php`](+c+ontroller/+a+dmin/+r+eports+c+ontroller~2ephp.md) · [`templates/Admin/Reports/index.php`](../../../../../templates/Admin/Reports/index.php)
- Page `Books/index.php` · [PHP file `src/Controller/BooksController.php`](+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`templates/Books/index.php`](../../../../../templates/Books/index.php)
- Page `Books/label.php` · [PHP file `src/Controller/BooksController.php`](+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`templates/Books/label.php`](../../../../../templates/Books/label.php)
- Page `Books/view.php` · [PHP file `src/Controller/BooksController.php`](+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`templates/Books/view.php`](../../../../../templates/Books/view.php)
- Page `Members/index.php` · [PHP file `src/Controller/MembersController.php`](+c+ontroller/+m+embers+c+ontroller~2ephp.md) · [`templates/Members/index.php`](../../../../../templates/Members/index.php)
- Page `Members/view.php` · [PHP file `src/Controller/MembersController.php`](+c+ontroller/+m+embers+c+ontroller~2ephp.md) · [`templates/Members/view.php`](../../../../../templates/Members/view.php)
- Page `Notes/index.php` · [PHP file `src/Controller/NotesController.php`](+c+ontroller/+n+otes+c+ontroller~2ephp.md) · [`templates/Notes/index.php`](../../../../../templates/Notes/index.php)

## Uses

- [settings `config`](../config.md) · approximate · 1 relation of a part inside · [`src/Controller/BooksController.php:34`](../../../../../src/Controller/BooksController.php#L34)
- [folder `src/Model`](+m+odel.md) · approximate · 5 relations of parts inside · [`src/Controller/Admin/ReportsController.php:14`](../../../../../src/Controller/Admin/ReportsController.php#L14)
- [folder `src/Service`](+s+ervice.md) · exact · 1 relation of a part inside · [`src/Controller/BooksController.php:5`](../../../../../src/Controller/BooksController.php#L5)
- [templates `templates`](../templates.md) · exact · 4 relations of parts inside · [`src/Controller/Admin/ReportsController.php:12`](../../../../../src/Controller/Admin/ReportsController.php#L12)

Indirect: 1 more part, through the parts above.

## Used by

- [settings `config`](../config.md) · exact · 4 relations of parts inside · [`config/routes.php:17`](../../../../../config/routes.php#L17)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::this
  php_app___Aroot__src___Pm_Podel["folder Model"]
  php_app___Aroot__src___Ps_Pervice["folder Service"]
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__config
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller --> php_app___Aroot__src___Ps_Pervice
  php_app___Aroot__src___Pc_Pontroller --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 5 parts inside, 4 related parts outside and 13 relations.

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  php_app___Aroot__src___Ps_Pervice["folder Service"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  subgraph php_app___Aroot__src___Pc_Pontroller ["CakePHP controllers Controller"]
    php_app___Aroot__src___Pc_Pontroller___Pa_Ppp_Pc_Pontroller_T2ephp["PHP file AppController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp["PHP file BooksController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pm_Pembers_Pc_Pontroller_T2ephp["PHP file MembersController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pn_Potes_Pc_Pontroller_T2ephp["PHP file NotesController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin["folder Admin"]
  end
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pm_Pembers_Pc_Pontroller_T2ephp
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pn_Potes_Pc_Pontroller_T2ephp
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin
  php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp -.-> php_app___Aroot__config
  php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp --> php_app___Aroot__src___Ps_Pervice
  php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  php_app___Aroot__src___Pc_Pontroller___Pm_Pembers_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Pm_Pembers_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  php_app___Aroot__src___Pc_Pontroller___Pn_Potes_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin --> php_app___Aroot__templates
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Controller/AppController.php`](+c+ontroller/+a+pp+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 0
- [PHP file `src/Controller/BooksController.php`](+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · Shows the books and lends them. · uses 4, used by 1
- [PHP file `src/Controller/MembersController.php`](+c+ontroller/+m+embers+c+ontroller~2ephp.md) · Shows the members of the reading room. · uses 2, used by 1
- [PHP file `src/Controller/NotesController.php`](+c+ontroller/+n+otes+c+ontroller~2ephp.md) · Shows the notes of the team. · uses 1, used by 1
- [folder `src/Controller/Admin`](+c+ontroller/+a+dmin.md) · No description yet. · uses 2, used by 1
