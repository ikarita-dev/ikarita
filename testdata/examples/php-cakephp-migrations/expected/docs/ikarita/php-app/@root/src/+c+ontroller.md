---
type: Part
title: "CakePHP controllers src/Controller"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `choir`](../../@root.md) › [folder `src`](../src.md) › CakePHP controllers `src/Controller`

# CakePHP controllers `src/Controller`

- Kind: CakePHP controllers
- Code: [`src/Controller/AppController.php`](../../../../../src/Controller/AppController.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /` · [PHP file `src/Controller/SongsController.php`](+c+ontroller/+s+ongs+c+ontroller~2ephp.md) · [`src/Controller/SongsController.php:10`](../../../../../src/Controller/SongsController.php#L10)
- REST `ANY /concerts/{id}` · [PHP file `src/Controller/ConcertsController.php`](+c+ontroller/+c+oncerts+c+ontroller~2ephp.md) · [`src/Controller/ConcertsController.php:10`](../../../../../src/Controller/ConcertsController.php#L10)
- REST `ANY /concerts/{id}/cancel` · [PHP file `src/Controller/ConcertsController.php`](+c+ontroller/+c+oncerts+c+ontroller~2ephp.md) · [`src/Controller/ConcertsController.php:16`](../../../../../src/Controller/ConcertsController.php#L16)
- Page `Concerts/view.php` · [PHP file `src/Controller/ConcertsController.php`](+c+ontroller/+c+oncerts+c+ontroller~2ephp.md) · [`templates/Concerts/view.php`](../../../../../templates/Concerts/view.php)
- Page `Songs/index.php` · [PHP file `src/Controller/SongsController.php`](+c+ontroller/+s+ongs+c+ontroller~2ephp.md) · [`templates/Songs/index.php`](../../../../../templates/Songs/index.php)

## Uses

- [folder `src/Model`](+m+odel.md) · approximate · 3 relations of parts inside · [`src/Controller/ConcertsController.php:12`](../../../../../src/Controller/ConcertsController.php#L12)
- [templates `templates`](../templates.md) · exact · 2 relations of parts inside · [`src/Controller/ConcertsController.php:10`](../../../../../src/Controller/ConcertsController.php#L10)

Indirect: 1 more part, through the parts above.

## Used by

- [settings `config`](../config.md) · exact · 2 relations of parts inside · [`config/routes.php:8`](../../../../../config/routes.php#L8)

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

This part has 3 parts inside, 3 related parts outside and 6 relations.

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  subgraph php_app___Aroot__src___Pc_Pontroller ["CakePHP controllers Controller"]
    php_app___Aroot__src___Pc_Pontroller___Pa_Ppp_Pc_Pontroller_T2ephp["PHP file AppController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pc_Poncerts_Pc_Pontroller_T2ephp["PHP file ConcertsController.php"]
    php_app___Aroot__src___Pc_Pontroller___Ps_Pongs_Pc_Pontroller_T2ephp["PHP file SongsController.php"]
  end
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pc_Poncerts_Pc_Pontroller_T2ephp
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Ps_Pongs_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Pc_Poncerts_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Pc_Poncerts_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  php_app___Aroot__src___Pc_Pontroller___Ps_Pongs_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Ps_Pongs_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Controller/AppController.php`](+c+ontroller/+a+pp+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 0
- [PHP file `src/Controller/ConcertsController.php`](+c+ontroller/+c+oncerts+c+ontroller~2ephp.md) · Shows a concert, and cancels it. · uses 2, used by 1
- [PHP file `src/Controller/SongsController.php`](+c+ontroller/+s+ongs+c+ontroller~2ephp.md) · Shows the songs that the choir knows. · uses 2, used by 1
