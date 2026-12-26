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
- routes that a package adds
  - [`config/routes/security.yaml:1`](../../config/routes/security.yaml#L1)
- routes whose controller is not on the map
  - [`config/routes.yaml:21`](../../config/routes.yaml#L21)
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the content of Blade, Twig and PHP templates
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux
- views with a name that is not a fixed text
  - [`src/Controller/BookController.php:36`](../../src/Controller/BookController.php#L36)

## Descriptions

16 of 21 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [JavaScript file `assets/loans/index.js`](php-app/@root/assets/loans/index~2ejs.md) · [`assets/loans/index.js`](../../assets/loans/index.js)
- [browser code `assets`](php-app/@root/assets.md) · [`assets/app.js`](../../assets/app.js)
- [folder `assets/loans`](php-app/@root/assets/loans.md) · [`assets/loans/index.js`](../../assets/loans/index.js)
- [PHP file `src/Command/CountCommand.php`](php-app/@root/src/+c+ommand/+c+ount+c+ommand~2ephp.md) · [`src/Command/CountCommand.php`](../../src/Command/CountCommand.php)
- [PHP file `src/Command/LoanCommands.php`](php-app/@root/src/+c+ommand/+l+oan+c+ommands~2ephp.md) · [`src/Command/LoanCommands.php`](../../src/Command/LoanCommands.php)
- [PHP file `src/Command/RemindCommand.php`](php-app/@root/src/+c+ommand/+r+emind+c+ommand~2ephp.md) · [`src/Command/RemindCommand.php`](../../src/Command/RemindCommand.php)
- [PHP file `src/Controller/HomeController.php`](php-app/@root/src/+c+ontroller/+h+ome+c+ontroller~2ephp.md) · [`src/Controller/HomeController.php`](../../src/Controller/HomeController.php)
- [PHP file `src/Controller/LegacyController.php`](php-app/@root/src/+c+ontroller/+l+egacy+c+ontroller~2ephp.md) · [`src/Controller/LegacyController.php`](../../src/Controller/LegacyController.php)
- [PHP file `src/Desk/ReturnController.php`](php-app/@root/src/+d+esk/+r+eturn+c+ontroller~2ephp.md) · [`src/Desk/ReturnController.php`](../../src/Desk/ReturnController.php)
- [PHP file `src/Kernel.php`](php-app/@root/src/+k+ernel~2ephp.md) · [`src/Kernel.php`](../../src/Kernel.php)
- [folder `src`](php-app/@root/src.md) · [`src/Command/CountCommand.php`](../../src/Command/CountCommand.php)
- [Symfony commands `src/Command`](php-app/@root/src/+c+ommand.md) · [`src/Command/CountCommand.php`](../../src/Command/CountCommand.php)
- [Symfony controllers `src/Controller`](php-app/@root/src/+c+ontroller.md) · [`src/Controller/BookController.php`](../../src/Controller/BookController.php)
- [folder `src/Desk`](php-app/@root/src/+d+esk.md) · [`src/Desk/ReturnController.php`](../../src/Desk/ReturnController.php)
- [folder `src/Info`](php-app/@root/src/+i+nfo.md) · [`src/Info/OpeningHours.php`](../../src/Info/OpeningHours.php)
- [folder `src/Mail`](php-app/@root/src/+m+ail.md) · [`src/Mail/ReminderMailer.php`](../../src/Mail/ReminderMailer.php)

## The top of the repository

The top of the repository has 2 parts and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot("Symfony app library · website")
  outside_service__service_stripe[/"payment service Stripe"/]
  php_app___Aroot --> outside_service__service_stripe
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [Symfony app `library`](php-app/@root.md) · website · The loans of a town library, for its readers and its desk. · uses 1, used by 0

### Row 2

- [payment service `Stripe`](outside-service/service-stripe.md) · Payment service. · uses 0, used by 1
