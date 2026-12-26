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
- job schedules in code
  - [`src/MainSchedule.php:24`](../../src/MainSchedule.php#L24)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the content of Blade, Twig and PHP templates
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

9 of 11 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [PHP file `src/Command/RepairCommand.php`](php-app/@root/src/+c+ommand/+r+epair+c+ommand~2ephp.md) · [`src/Command/RepairCommand.php`](../../src/Command/RepairCommand.php)
- [PHP file `src/MainSchedule.php`](php-app/@root/src/+m+ain+s+chedule~2ephp.md) · [`src/MainSchedule.php`](../../src/MainSchedule.php)
- [PHP file `src/MessageHandler/CountBikesHandler.php`](php-app/@root/src/+m+essage+h+andler/+c+ount+b+ikes+h+andler~2ephp.md) · [`src/MessageHandler/CountBikesHandler.php`](../../src/MessageHandler/CountBikesHandler.php)
- [PHP file `src/Task/Cleaner.php`](php-app/@root/src/+t+ask/+c+leaner~2ephp.md) · [`src/Task/Cleaner.php`](../../src/Task/Cleaner.php)
- [folder `src`](php-app/@root/src.md) · [`src/Command/RepairCommand.php`](../../src/Command/RepairCommand.php)
- [Symfony commands `src/Command`](php-app/@root/src/+c+ommand.md) · [`src/Command/RepairCommand.php`](../../src/Command/RepairCommand.php)
- [Messenger messages `src/Message`](php-app/@root/src/+m+essage.md) · [`src/Message/CountBikes.php`](../../src/Message/CountBikes.php)
- [message handlers `src/MessageHandler`](php-app/@root/src/+m+essage+h+andler.md) · [`src/MessageHandler/CountBikesHandler.php`](../../src/MessageHandler/CountBikesHandler.php)
- [folder `src/Task`](php-app/@root/src/+t+ask.md) · [`src/Task/Cleaner.php`](../../src/Task/Cleaner.php)

## The top of the repository

The top of the repository has 4 parts and 3 relations.

```mermaid
flowchart TB
  php_app___Aroot("Symfony app bikes · website")
  job__symfony_schedule__Pc_Pleaner_T3a_T3aclean>"Symfony schedule Cleaner::clean"]
  job__symfony_schedule__Pc_Pount_Pb_Pikes>"Symfony schedule CountBikes"]
  job__symfony_schedule_bikes_T3arepair>"Symfony schedule bikes:repair"]
  job__symfony_schedule__Pc_Pleaner_T3a_T3aclean --> php_app___Aroot
  job__symfony_schedule__Pc_Pount_Pb_Pikes --> php_app___Aroot
  job__symfony_schedule_bikes_T3arepair --> php_app___Aroot
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows. The jobs are in the first rows.

### Row 1

- [Symfony schedule `Cleaner::clean`](job/symfony-schedule-+c+leaner~3a~3aclean.md) · Symfony schedule. · uses 1, used by 0
- [Symfony schedule `CountBikes`](job/symfony-schedule-+c+ount+b+ikes.md) · Symfony schedule. · uses 1, used by 0
- [Symfony schedule `bikes:repair`](job/symfony-schedule-bikes~3arepair.md) · Symfony schedule. · uses 1, used by 0

### Row 2

- [Symfony app `bikes`](php-app/@root.md) · website · The bikes of a town: where they are and who repairs them. · uses 0, used by 3
