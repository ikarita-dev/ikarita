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

- Go code that build constraints exclude for linux/amd64
- Go imports that a replace directive sends to a different module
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
- static folders of Go code in a library other than net/http, Gin, Echo and Fiber
- tests, examples, benchmarks and build scripts
- the content of Blade, Twig and PHP templates
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

5 of 10 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [PHP file `lib/config.php`](php-app/@root/lib/config~2ephp.md) · [`lib/config.php`](../../lib/config.php)
- [PHP file `lib/format.php`](php-app/@root/lib/format~2ephp.md) · [`lib/format.php`](../../lib/format.php)
- [PHP file `tools/check.php`](php-app/@root/tools/check~2ephp.md) · [`tools/check.php`](../../tools/check.php)
- [folder `lib`](php-app/@root/lib.md) · [`lib/config.php`](../../lib/config.php)
- [folder `tools`](php-app/@root/tools.md) · [`tools/check.php`](../../tools/check.php)

## The top of the repository

The top of the repository has 2 parts and 0 relations.

```mermaid
flowchart TB
  go_module___Aroot{{"Go module example.com/prices"}}
  php_app___Aroot("PHP website .")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Go module `example.com/prices`](go-module/@root.md) · Package main sends the prices of the day to the website. · uses 0, used by 0
- [PHP website `.`](php-app/@root.md) · The first page of the price list: it shows the prices of today. · uses 0, used by 0
