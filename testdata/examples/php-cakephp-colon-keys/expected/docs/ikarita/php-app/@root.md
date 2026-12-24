---
type: Part
title: "CakePHP app market"
description: "The stalls and the baskets of a street market."
x-ikarita-format: "1"
---

[Map](../README.md) › CakePHP app `market`

# CakePHP app `market`

- Kind: CakePHP app
- Output: website
- Code: [`composer.json`](../../../composer.json)
- Tags: `cakephp/cakephp`

## What it does

The `description` in `composer.json`: The stalls and the baskets of a street market.

Not on the map: 1 configuration file.

## Entry points and pages

- REST `ANY /` · [PHP file `src/Controller/PagesController.php`](@root/src/+c+ontroller/+p+ages+c+ontroller~2ephp.md) · [`src/Controller/PagesController.php:8`](../../../src/Controller/PagesController.php#L8)
- REST `ANY /admins/stalls` · [PHP file `src/Controller/Admins/StallsController.php`](@root/src/+c+ontroller/+a+dmins/+s+talls+c+ontroller~2ephp.md) · [`src/Controller/Admins/StallsController.php:10`](../../../src/Controller/Admins/StallsController.php#L10)
- REST `ANY /admins/stalls/close-all/*` · [PHP file `src/Controller/Admins/StallsController.php`](@root/src/+c+ontroller/+a+dmins/+s+talls+c+ontroller~2ephp.md) · [`src/Controller/Admins/StallsController.php:18`](../../../src/Controller/Admins/StallsController.php#L18)
- REST `ANY /admins/stalls/open/*` · [PHP file `src/Controller/Admins/StallsController.php`](@root/src/+c+ontroller/+a+dmins/+s+talls+c+ontroller~2ephp.md) · [`src/Controller/Admins/StallsController.php:14`](../../../src/Controller/Admins/StallsController.php#L14)
- REST `ANY /admins/traders` · [PHP file `src/Controller/Admins/TradersController.php`](@root/src/+c+ontroller/+a+dmins/+t+raders+c+ontroller~2ephp.md) · [`src/Controller/Admins/TradersController.php:10`](../../../src/Controller/Admins/TradersController.php#L10)
- REST `ANY /admins/traders/view/*` · [PHP file `src/Controller/Admins/TradersController.php`](@root/src/+c+ontroller/+a+dmins/+t+raders+c+ontroller~2ephp.md) · [`src/Controller/Admins/TradersController.php:14`](../../../src/Controller/Admins/TradersController.php#L14)
- REST `ANY /baskets/add/*` · [PHP file `src/Controller/Market/BasketsController.php`](@root/src/+c+ontroller/+m+arket/+b+askets+c+ontroller~2ephp.md) · [`src/Controller/Market/BasketsController.php:14`](../../../src/Controller/Market/BasketsController.php#L14)
- REST `ANY /baskets/index/*` · [PHP file `src/Controller/Market/BasketsController.php`](@root/src/+c+ontroller/+m+arket/+b+askets+c+ontroller~2ephp.md) · [`src/Controller/Market/BasketsController.php:10`](../../../src/Controller/Market/BasketsController.php#L10)
- REST `ANY /baskets/remove-item/*` · [PHP file `src/Controller/Market/BasketsController.php`](@root/src/+c+ontroller/+m+arket/+b+askets+c+ontroller~2ephp.md) · [`src/Controller/Market/BasketsController.php:18`](../../../src/Controller/Market/BasketsController.php#L18)
- REST `ANY /fruits/index/*` · [PHP file `src/Controller/Market/FruitsController.php`](@root/src/+c+ontroller/+m+arket/+f+ruits+c+ontroller~2ephp.md) · [`src/Controller/Market/FruitsController.php:10`](../../../src/Controller/Market/FruitsController.php#L10)
- REST `ANY /fruits/ripe/*` · [PHP file `src/Controller/Market/FruitsController.php`](@root/src/+c+ontroller/+m+arket/+f+ruits+c+ontroller~2ephp.md) · [`src/Controller/Market/FruitsController.php:14`](../../../src/Controller/Market/FruitsController.php#L14)
- REST `ANY /health` · [PHP file `src/Controller/HealthController.php`](@root/src/+c+ontroller/+h+ealth+c+ontroller~2ephp.md) · [`src/Controller/HealthController.php:8`](../../../src/Controller/HealthController.php#L8)
- REST `ANY /pages/*` · [PHP file `src/Controller/PagesController.php`](@root/src/+c+ontroller/+p+ages+c+ontroller~2ephp.md) · [`src/Controller/PagesController.php:8`](../../../src/Controller/PagesController.php#L8)
- REST `GET /partners/prices` · [PHP file `src/Controller/PricesController.php`](@root/src/+c+ontroller/+p+rices+c+ontroller~2ephp.md) · [`src/Controller/PricesController.php:8`](../../../src/Controller/PricesController.php#L8)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 2 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph php_app___Aroot ["CakePHP app market · website"]
    php_app___Aroot__config["settings config"]
    php_app___Aroot__src["folder src"]
  end
  php_app___Aroot__config --> php_app___Aroot__src
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `2 .php`. · uses 1, used by 0

### Row 2

- [folder `src`](@root/src.md) · No description yet. · uses 0, used by 1
