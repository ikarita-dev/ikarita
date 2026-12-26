---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## The path of a request

In [CakePHP app `market`](php-app/@root.md):

- The way in: [routes `config/routes.php`](php-app/@root/config/routes~2ephp.md) · URLs: 14, 5 of them under /admins
- The code that answers: [CakePHP controllers `src/Controller`](php-app/@root/src/+c+ontroller.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that use its file: check them after a change of it.

## What the map did not look for

- PHP code in configuration files
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- actions whose name no address reaches: DashedRoute of CakePHP changes it
  - [`src/Controller/Admins/TradersController.php:18`](../../src/Controller/Admins/TradersController.php#L18)
- calls over the network with no fixed address or path in the code
- classes and functions that a service container, a facade, a hook or a name in a string gives
- controllers that no route of the map reaches
  - [`src/Controller/OldExportsController.php:6`](../../src/Controller/OldExportsController.php#L6)
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the content of Blade, Twig and PHP templates
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

14 of 15 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [PHP file `src/Application.php`](php-app/@root/src/+a+pplication~2ephp.md) · [`src/Application.php`](../../src/Application.php)
- [PHP file `src/Controller/Admins/StallsController.php`](php-app/@root/src/+c+ontroller/+a+dmins/+s+talls+c+ontroller~2ephp.md) · [`src/Controller/Admins/StallsController.php`](../../src/Controller/Admins/StallsController.php)
- [PHP file `src/Controller/Admins/TradersController.php`](php-app/@root/src/+c+ontroller/+a+dmins/+t+raders+c+ontroller~2ephp.md) · [`src/Controller/Admins/TradersController.php`](../../src/Controller/Admins/TradersController.php)
- [PHP file `src/Controller/AppController.php`](php-app/@root/src/+c+ontroller/+a+pp+c+ontroller~2ephp.md) · [`src/Controller/AppController.php`](../../src/Controller/AppController.php)
- [PHP file `src/Controller/HealthController.php`](php-app/@root/src/+c+ontroller/+h+ealth+c+ontroller~2ephp.md) · [`src/Controller/HealthController.php`](../../src/Controller/HealthController.php)
- [PHP file `src/Controller/Market/BasketsController.php`](php-app/@root/src/+c+ontroller/+m+arket/+b+askets+c+ontroller~2ephp.md) · [`src/Controller/Market/BasketsController.php`](../../src/Controller/Market/BasketsController.php)
- [PHP file `src/Controller/Market/FruitsController.php`](php-app/@root/src/+c+ontroller/+m+arket/+f+ruits+c+ontroller~2ephp.md) · [`src/Controller/Market/FruitsController.php`](../../src/Controller/Market/FruitsController.php)
- [PHP file `src/Controller/OldExportsController.php`](php-app/@root/src/+c+ontroller/+o+ld+e+xports+c+ontroller~2ephp.md) · [`src/Controller/OldExportsController.php`](../../src/Controller/OldExportsController.php)
- [PHP file `src/Controller/PagesController.php`](php-app/@root/src/+c+ontroller/+p+ages+c+ontroller~2ephp.md) · [`src/Controller/PagesController.php`](../../src/Controller/PagesController.php)
- [PHP file `src/Controller/PricesController.php`](php-app/@root/src/+c+ontroller/+p+rices+c+ontroller~2ephp.md) · [`src/Controller/PricesController.php`](../../src/Controller/PricesController.php)
- [folder `src`](php-app/@root/src.md) · [`src/Application.php`](../../src/Application.php)
- [CakePHP controllers `src/Controller`](php-app/@root/src/+c+ontroller.md) · [`src/Controller/Admins/StallsController.php`](../../src/Controller/Admins/StallsController.php)
- [folder `src/Controller/Admins`](php-app/@root/src/+c+ontroller/+a+dmins.md) · [`src/Controller/Admins/StallsController.php`](../../src/Controller/Admins/StallsController.php)
- [folder `src/Controller/Market`](php-app/@root/src/+c+ontroller/+m+arket.md) · [`src/Controller/Market/BasketsController.php`](../../src/Controller/Market/BasketsController.php)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  php_app___Aroot("CakePHP app market · website")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [CakePHP app `market`](php-app/@root.md) · website · The stalls and the baskets of a street market. · uses 0, used by 0
