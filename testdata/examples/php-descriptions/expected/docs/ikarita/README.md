---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- PHP code in configuration files
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- classes and functions that a service container, a facade, a hook or a name in a string gives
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

8 of 16 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [PHP file `src/Billing/Bill.php`](php-app/@root/src/+b+illing/+b+ill~2ephp.md) · [`src/Billing/Bill.php`](../../src/Billing/Bill.php)
- [PHP file `src/Inherited.php`](php-app/@root/src/+i+nherited~2ephp.md) · [`src/Inherited.php`](../../src/Inherited.php)
- [PHP file `src/OnlyTags.php`](php-app/@root/src/+o+nly+t+ags~2ephp.md) · [`src/OnlyTags.php`](../../src/OnlyTags.php)
- [PHP file `src/OrdersTable.php`](php-app/@root/src/+o+rders+t+able~2ephp.md) · [`src/OrdersTable.php`](../../src/OrdersTable.php)
- [PHP file `src/Repeated.php`](php-app/@root/src/+r+epeated~2ephp.md) · [`src/Repeated.php`](../../src/Repeated.php)
- [PHP file `src/Slashes.php`](php-app/@root/src/+s+lashes~2ephp.md) · [`src/Slashes.php`](../../src/Slashes.php)
- [PHP file `src/legal.php`](php-app/@root/src/legal~2ephp.md) · [`src/legal.php`](../../src/legal.php)
- [folder `src`](php-app/@root/src.md) · [`src/Attributes.php`](../../src/Attributes.php)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  php_app___Aroot("Composer package acme/texts · library")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Composer package `acme/texts`](php-app/@root.md) · library · Shows which comments of PHP code are a description. · uses 0, used by 0
