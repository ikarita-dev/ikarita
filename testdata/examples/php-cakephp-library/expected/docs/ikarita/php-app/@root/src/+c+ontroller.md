---
type: Part
title: "CakePHP controllers src/Controller"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `.`](../../@root.md) › [folder `src`](../src.md) › CakePHP controllers `src/Controller`

# CakePHP controllers `src/Controller`

- Kind: CakePHP controllers
- Code: [`src/Controller/AppController.php`](../../../../../src/Controller/AppController.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /Books` · [PHP file `src/Controller/BooksController.php`](+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`src/Controller/BooksController.php:12`](../../../../../src/Controller/BooksController.php#L12)
- Page `Books/index.php` · [PHP file `src/Controller/BooksController.php`](+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`templates/Books/index.php`](../../../../../templates/Books/index.php)

## Uses

- [folder `src/Model`](+m+odel.md) · approximate · 2 relations of parts inside · [`src/Controller/BooksController.php:14`](../../../../../src/Controller/BooksController.php#L14)
- [templates `templates`](../templates.md) · exact · 1 relation of a part inside · [`src/Controller/BooksController.php:12`](../../../../../src/Controller/BooksController.php#L12)

Indirect: 2 more parts, through the parts above.

## Used by

- [settings `config`](../config.md) · exact · 1 relation of a part inside · [`config/routes.php:7`](../../../../../config/routes.php#L7)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::this
  php_app___Aroot__src___Pm_Podel["folder Model"]
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  subgraph php_app___Aroot__src___Pc_Pontroller ["CakePHP controllers Controller"]
    php_app___Aroot__src___Pc_Pontroller___Pa_Ppp_Pc_Pontroller_T2ephp["PHP file AppController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp["PHP file BooksController.php"]
  end
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Controller/AppController.php`](+c+ontroller/+a+pp+c+ontroller~2ephp.md) · Application Controller · uses 0, used by 0
- [PHP file `src/Controller/BooksController.php`](+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · No description yet. · uses 2, used by 1
