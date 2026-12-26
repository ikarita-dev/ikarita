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

12 of 18 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [JavaScript file `api/assets/app.js`](php-app/api/assets/app~2ejs.md) · [`api/assets/app.js`](../../api/assets/app.js)
- [JavaScript file `api/assets/controllers/menu_controller.js`](php-app/api/assets/controllers/menu_controller~2ejs.md) · [`api/assets/controllers/menu_controller.js`](../../api/assets/controllers/menu_controller.js)
- [browser code `api/assets`](php-app/api/assets.md) · [`api/assets/app.js`](../../api/assets/app.js)
- [folder `api/assets/controllers`](php-app/api/assets/controllers.md) · [`api/assets/controllers/menu_controller.js`](../../api/assets/controllers/menu_controller.js)
- [PHP file `api/src/Kernel.php`](php-app/api/src/+k+ernel~2ephp.md) · [`api/src/Kernel.php`](../../api/src/Kernel.php)
- [PHP file `api/src/Repository/TicketRepository.php`](php-app/api/src/+r+epository/+t+icket+r+epository~2ephp.md) · [`api/src/Repository/TicketRepository.php`](../../api/src/Repository/TicketRepository.php)
- [folder `api/src`](php-app/api/src.md) · [`api/src/Controller/TicketController.php`](../../api/src/Controller/TicketController.php)
- [Symfony controllers `api/src/Controller`](php-app/api/src/+c+ontroller.md) · [`api/src/Controller/TicketController.php`](../../api/src/Controller/TicketController.php)
- [Doctrine entities `api/src/Entity`](php-app/api/src/+e+ntity.md) · [`api/src/Entity/Agent.php`](../../api/src/Entity/Agent.php)
- [Messenger messages `api/src/Message`](php-app/api/src/+m+essage.md) · [`api/src/Message/CloseTicket.php`](../../api/src/Message/CloseTicket.php)
- [message handlers `api/src/MessageHandler`](php-app/api/src/+m+essage+h+andler.md) · [`api/src/MessageHandler/CloseTicketHandler.php`](../../api/src/MessageHandler/CloseTicketHandler.php)
- [Doctrine repositories `api/src/Repository`](php-app/api/src/+r+epository.md) · [`api/src/Repository/TicketRepository.php`](../../api/src/Repository/TicketRepository.php)

## The top of the repository

The top of the repository has 3 parts and 2 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  php_app__api("Symfony app api · website")
  outside_service__service_postmark[/"email service Postmark"/]
  php_app__api --> data_store__database_postgresql
  php_app__api --> outside_service__service_postmark
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [Symfony app `api`](php-app/api.md) · website · The help desk: customers write tickets and agents answer them. · uses 2, used by 0

### Row 2

- [PostgreSQL database `PostgreSQL`](data-store/database-postgresql.md) · PostgreSQL database. · uses 0, used by 1

### Row 3

- [email service `Postmark`](outside-service/service-postmark.md) · Email service. · uses 0, used by 1
