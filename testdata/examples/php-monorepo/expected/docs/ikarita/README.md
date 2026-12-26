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
- the way in of this app: no pattern of this tool knows its routes
  - [`apps/admin/composer.json`](../../apps/admin/composer.json)

## Descriptions

6 of 11 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Laravel app `apps/admin`](php-app/apps-admin.md) · [`apps/admin/composer.json`](../../apps/admin/composer.json)
- [folder `apps/admin/app`](php-app/apps-admin/app.md) · [`apps/admin/app/Http/Controllers/RuleController.php`](../../apps/admin/app/Http/Controllers/RuleController.php)
- [folder `apps/admin/app/Http`](php-app/apps-admin/app/+h+ttp.md) · [`apps/admin/app/Http/Controllers/RuleController.php`](../../apps/admin/app/Http/Controllers/RuleController.php)
- [Laravel controllers `apps/admin/app/Http/Controllers`](php-app/apps-admin/app/+h+ttp/+c+ontrollers.md) · [`apps/admin/app/Http/Controllers/RuleController.php`](../../apps/admin/app/Http/Controllers/RuleController.php)
- [folder `packages/money/src`](php-app/packages-money/src.md) · [`packages/money/src/Amount.php`](../../packages/money/src/Amount.php)
- [folder `packages/tax/src`](php-app/packages-tax/src.md) · [`packages/tax/src/Rule.php`](../../packages/tax/src/Rule.php)

## The top of the repository

The top of the repository has 3 parts and 3 relations.

```mermaid
flowchart TB
  php_app__apps_admin("Laravel app apps/admin · website")
  php_app__packages_money("Composer package packages/money · library")
  php_app__packages_tax("Composer package packages/tax · library")
  php_app__apps_admin --> php_app__packages_money
  php_app__apps_admin --> php_app__packages_tax
  php_app__packages_tax --> php_app__packages_money
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Laravel app `apps/admin`](php-app/apps-admin.md) · website · No description yet. · uses 2, used by 0

### Row 2

- [Composer package `packages/money`](php-app/packages-money.md) · library · Amounts of money with their currency. · uses 0, used by 2
- [Composer package `packages/tax`](php-app/packages-tax.md) · library · The tax rules of each country. · uses 1, used by 1
