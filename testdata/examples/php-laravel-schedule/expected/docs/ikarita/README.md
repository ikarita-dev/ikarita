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

In [Laravel app `weather`](php-app/@root.md):

- The way in: [routes `routes`](php-app/@root/routes.md) · URLs: 0
- The code that answers: [routes `routes`](php-app/@root/routes.md)

## What the map did not look for

- PHP code in configuration files
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- classes and functions that a service container, a facade, a hook or a name in a string gives
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- job schedules in code
  - [`routes/console.php:21`](../../routes/console.php#L21)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the content of Blade, Twig and PHP templates
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

4 of 7 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [folder `app`](php-app/@root/app.md) · [`app/Console/Commands/WarnOfStorms.php`](../../app/Console/Commands/WarnOfStorms.php)
- [folder `app/Console`](php-app/@root/app/+c+onsole.md) · [`app/Console/Commands/WarnOfStorms.php`](../../app/Console/Commands/WarnOfStorms.php)
- [Artisan commands `app/Console/Commands`](php-app/@root/app/+c+onsole/+c+ommands.md) · [`app/Console/Commands/WarnOfStorms.php`](../../app/Console/Commands/WarnOfStorms.php)
- [queued jobs `app/Jobs`](php-app/@root/app/+j+obs.md) · [`app/Jobs/MeasureTowns.php`](../../app/Jobs/MeasureTowns.php)

## The top of the repository

The top of the repository has 7 parts and 6 relations.

```mermaid
flowchart TB
  job__laravel_schedule__Pm_Peasure_Pt_Powns>"Laravel schedule MeasureTowns"]
  job__laravel_schedule_closure_T20at_T20line_T2016>"Laravel schedule closure at line 16"]
  job__laravel_schedule_node>"Laravel schedule node"]
  job__laravel_schedule_prune_T20old_T20measures>"Laravel schedule prune old measures"]
  job__laravel_schedule_storms_T3awarn>"Laravel schedule storms:warn"]
  job__laravel_schedule_towns_T3acount>"Laravel schedule towns:count"]
  php_app___Aroot("Laravel app weather · website")
  job__laravel_schedule__Pm_Peasure_Pt_Powns --> php_app___Aroot
  job__laravel_schedule_closure_T20at_T20line_T2016 --> php_app___Aroot
  job__laravel_schedule_node --> php_app___Aroot
  job__laravel_schedule_prune_T20old_T20measures --> php_app___Aroot
  job__laravel_schedule_storms_T3awarn --> php_app___Aroot
  job__laravel_schedule_towns_T3acount --> php_app___Aroot
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows. The jobs are in the first rows.

### Row 1

- [Laravel schedule `MeasureTowns`](job/laravel-schedule-+m+easure+t+owns.md) · Laravel schedule. · uses 1, used by 0
- [Laravel schedule `closure at line 16`](job/laravel-schedule-closure~20at~20line~2016.md) · Laravel schedule. · uses 1, used by 0
- [Laravel schedule `node`](job/laravel-schedule-node.md) · Laravel schedule. · uses 1, used by 0
- [Laravel schedule `prune old measures`](job/laravel-schedule-prune~20old~20measures.md) · Laravel schedule. · uses 1, used by 0
- [Laravel schedule `storms:warn`](job/laravel-schedule-storms~3awarn.md) · Laravel schedule. · uses 1, used by 0
- [Laravel schedule `towns:count`](job/laravel-schedule-towns~3acount.md) · Laravel schedule. · uses 1, used by 0

### Row 2

- [Laravel app `weather`](php-app/@root.md) · website · The weather of ten towns, measured each hour. · uses 0, used by 6
