---
type: Part
title: "CakePHP controllers src/Controller"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `market`](../../@root.md) › [folder `src`](../src.md) › CakePHP controllers `src/Controller`

# CakePHP controllers `src/Controller`

- Kind: CakePHP controllers
- Code: [`src/Controller/Admins/StallsController.php`](../../../../../src/Controller/Admins/StallsController.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /` · [PHP file `src/Controller/PagesController.php`](+c+ontroller/+p+ages+c+ontroller~2ephp.md) · [`src/Controller/PagesController.php:8`](../../../../../src/Controller/PagesController.php#L8)
- REST `ANY /admins/stalls` · [PHP file `src/Controller/Admins/StallsController.php`](+c+ontroller/+a+dmins/+s+talls+c+ontroller~2ephp.md) · [`src/Controller/Admins/StallsController.php:10`](../../../../../src/Controller/Admins/StallsController.php#L10)
- REST `ANY /admins/stalls/close-all/*` · [PHP file `src/Controller/Admins/StallsController.php`](+c+ontroller/+a+dmins/+s+talls+c+ontroller~2ephp.md) · [`src/Controller/Admins/StallsController.php:18`](../../../../../src/Controller/Admins/StallsController.php#L18)
- REST `ANY /admins/stalls/open/*` · [PHP file `src/Controller/Admins/StallsController.php`](+c+ontroller/+a+dmins/+s+talls+c+ontroller~2ephp.md) · [`src/Controller/Admins/StallsController.php:14`](../../../../../src/Controller/Admins/StallsController.php#L14)
- REST `ANY /admins/traders` · [PHP file `src/Controller/Admins/TradersController.php`](+c+ontroller/+a+dmins/+t+raders+c+ontroller~2ephp.md) · [`src/Controller/Admins/TradersController.php:10`](../../../../../src/Controller/Admins/TradersController.php#L10)
- REST `ANY /admins/traders/view/*` · [PHP file `src/Controller/Admins/TradersController.php`](+c+ontroller/+a+dmins/+t+raders+c+ontroller~2ephp.md) · [`src/Controller/Admins/TradersController.php:14`](../../../../../src/Controller/Admins/TradersController.php#L14)
- REST `ANY /baskets/add/*` · [PHP file `src/Controller/Market/BasketsController.php`](+c+ontroller/+m+arket/+b+askets+c+ontroller~2ephp.md) · [`src/Controller/Market/BasketsController.php:14`](../../../../../src/Controller/Market/BasketsController.php#L14)
- REST `ANY /baskets/index/*` · [PHP file `src/Controller/Market/BasketsController.php`](+c+ontroller/+m+arket/+b+askets+c+ontroller~2ephp.md) · [`src/Controller/Market/BasketsController.php:10`](../../../../../src/Controller/Market/BasketsController.php#L10)
- REST `ANY /baskets/remove-item/*` · [PHP file `src/Controller/Market/BasketsController.php`](+c+ontroller/+m+arket/+b+askets+c+ontroller~2ephp.md) · [`src/Controller/Market/BasketsController.php:18`](../../../../../src/Controller/Market/BasketsController.php#L18)
- REST `ANY /fruits/index/*` · [PHP file `src/Controller/Market/FruitsController.php`](+c+ontroller/+m+arket/+f+ruits+c+ontroller~2ephp.md) · [`src/Controller/Market/FruitsController.php:10`](../../../../../src/Controller/Market/FruitsController.php#L10)
- REST `ANY /fruits/ripe/*` · [PHP file `src/Controller/Market/FruitsController.php`](+c+ontroller/+m+arket/+f+ruits+c+ontroller~2ephp.md) · [`src/Controller/Market/FruitsController.php:14`](../../../../../src/Controller/Market/FruitsController.php#L14)
- REST `ANY /health` · [PHP file `src/Controller/HealthController.php`](+c+ontroller/+h+ealth+c+ontroller~2ephp.md) · [`src/Controller/HealthController.php:8`](../../../../../src/Controller/HealthController.php#L8)
- REST `ANY /pages/*` · [PHP file `src/Controller/PagesController.php`](+c+ontroller/+p+ages+c+ontroller~2ephp.md) · [`src/Controller/PagesController.php:8`](../../../../../src/Controller/PagesController.php#L8)
- REST `GET /partners/prices` · [PHP file `src/Controller/PricesController.php`](+c+ontroller/+p+rices+c+ontroller~2ephp.md) · [`src/Controller/PricesController.php:8`](../../../../../src/Controller/PricesController.php#L8)

## Uses

None.

## Used by

- [settings `config`](../config.md) · exact · 7 relations of parts inside · [`config/routes.php:14`](../../../../../config/routes.php#L14)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::this
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 7 parts inside, 1 related part outside and 5 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Controller/AppController.php`](+c+ontroller/+a+pp+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 0
- [PHP file `src/Controller/HealthController.php`](+c+ontroller/+h+ealth+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 1
- [PHP file `src/Controller/OldExportsController.php`](+c+ontroller/+o+ld+e+xports+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 0
- [PHP file `src/Controller/PagesController.php`](+c+ontroller/+p+ages+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 1
- [PHP file `src/Controller/PricesController.php`](+c+ontroller/+p+rices+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 1
- [folder `src/Controller/Admins`](+c+ontroller/+a+dmins.md) · No description yet. · uses 0, used by 1

### Row 2

- [folder `src/Controller/Market`](+c+ontroller/+m+arket.md) · No description yet. · uses 0, used by 1
