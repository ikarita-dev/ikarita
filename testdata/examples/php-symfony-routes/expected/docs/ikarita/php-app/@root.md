---
type: Part
title: "Symfony app library"
description: "The loans of a town library, for its readers and its desk."
x-ikarita-format: "1"
---

[Map](../README.md) › Symfony app `library`

# Symfony app `library`

- Kind: Symfony app
- Output: website
- Code: [`composer.json`](../../../composer.json)
- Tags: `symfony/framework-bundle`

## What it does

The `description` in `composer.json`: The loans of a town library, for its readers and its desk.

Not on the map: 3 configuration files.

## Entry points and pages

- REST `ANY /` · [PHP file `src/Controller/HomeController.php`](@root/src/+c+ontroller/+h+ome+c+ontroller~2ephp.md) · [`src/Controller/HomeController.php:12`](../../../src/Controller/HomeController.php#L12)
- REST `ANY /a-propos` · [`config/routes.yaml:12`](../../../config/routes.yaml#L12)
- REST `ANY /about` · [`config/routes.yaml:12`](../../../config/routes.yaml#L12)
- REST `ANY /legacy` · [PHP file `src/Controller/LegacyController.php`](@root/src/+c+ontroller/+l+egacy+c+ontroller~2ephp.md) · [`src/Controller/LegacyController.php:14`](../../../src/Controller/LegacyController.php#L14)
- REST `DELETE /books/{id}/loan` · [PHP file `src/Controller/BookController.php`](@root/src/+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`src/Controller/BookController.php:32`](../../../src/Controller/BookController.php#L32)
- REST `GET /books` · [PHP file `src/Controller/BookController.php`](@root/src/+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`src/Controller/BookController.php:20`](../../../src/Controller/BookController.php#L20)
- REST `GET /books/page/{page}` · [PHP file `src/Controller/BookController.php`](@root/src/+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`src/Controller/BookController.php:20`](../../../src/Controller/BookController.php#L20)
- REST `GET /books/{slug}` · [PHP file `src/Controller/BookController.php`](@root/src/+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`src/Controller/BookController.php:26`](../../../src/Controller/BookController.php#L26)
- REST `GET /desk/returns` · [PHP file `src/Desk/ReturnController.php`](@root/src/+d+esk/+r+eturn+c+ontroller~2ephp.md) · [`src/Desk/ReturnController.php:12`](../../../src/Desk/ReturnController.php#L12)
- REST `GET /opening/{day?}` · [PHP file `src/Info/OpeningHours.php`](@root/src/+i+nfo/+o+pening+h+ours~2ephp.md) · [`src/Info/OpeningHours.php:12`](../../../src/Info/OpeningHours.php#L12)
- REST `HEAD /opening/{day?}` · [PHP file `src/Info/OpeningHours.php`](@root/src/+i+nfo/+o+pening+h+ours~2ephp.md) · [`src/Info/OpeningHours.php:12`](../../../src/Info/OpeningHours.php#L12)
- REST `POST /books/{id}/loan` · [PHP file `src/Controller/BookController.php`](@root/src/+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`src/Controller/BookController.php:32`](../../../src/Controller/BookController.php#L32)
- REST `POST /check` · [PHP file `src/Info/OpeningHours.php`](@root/src/+i+nfo/+o+pening+h+ours~2ephp.md) · [`src/Info/OpeningHours.php:17`](../../../src/Info/OpeningHours.php#L17)
- CLI `app:count` · [PHP file `src/Command/CountCommand.php`](@root/src/+c+ommand/+c+ount+c+ommand~2ephp.md) · [`src/Command/CountCommand.php:7`](../../../src/Command/CountCommand.php#L7)
- CLI `app:remind` · [PHP file `src/Command/RemindCommand.php`](@root/src/+c+ommand/+r+emind+c+ommand~2ephp.md) · [`src/Command/RemindCommand.php:10`](../../../src/Command/RemindCommand.php#L10)
- CLI `loan:close` · [PHP file `src/Command/LoanCommands.php`](@root/src/+c+ommand/+l+oan+c+ommands~2ephp.md) · [`src/Command/LoanCommands.php:10`](../../../src/Command/LoanCommands.php#L10)
- Page `book/list.html.twig` · [PHP file `src/Controller/BookController.php`](@root/src/+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`templates/book/list.html.twig`](../../../templates/book/list.html.twig)
- Page `book/show.html.twig` · [PHP file `src/Controller/BookController.php`](@root/src/+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`templates/book/show.html.twig`](../../../templates/book/show.html.twig)
- Page `desk/returns.html.twig` · [PHP file `src/Desk/ReturnController.php`](@root/src/+d+esk/+r+eturn+c+ontroller~2ephp.md) · [`templates/desk/returns.html.twig`](../../../templates/desk/returns.html.twig)
- Page `home.html.twig` · [PHP file `src/Controller/HomeController.php`](@root/src/+c+ontroller/+h+ome+c+ontroller~2ephp.md) · [`templates/home.html.twig`](../../../templates/home.html.twig)
- Page `mail/reminder.html.twig` · [PHP file `src/Mail/ReminderMailer.php`](@root/src/+m+ail/+r+eminder+m+ailer~2ephp.md) · [`templates/mail/reminder.html.twig`](../../../templates/mail/reminder.html.twig)
- Page `mail/reminder.txt.twig` · [PHP file `src/Mail/ReminderMailer.php`](@root/src/+m+ail/+r+eminder+m+ailer~2ephp.md) · [`templates/mail/reminder.txt.twig`](../../../templates/mail/reminder.txt.twig)
- Page `page/about.html.twig` · [`templates/page/about.html.twig`](../../../templates/page/about.html.twig)

## Uses

- [payment service `Stripe`](../outside-service/service-stripe.md) · exact · package `@stripe/stripe-js`, and 1 relation of a part inside · [`importmap.php:9`](../../../importmap.php#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot("Symfony app library · website"):::this
  outside_service__service_stripe[/"payment service Stripe"/]
  php_app___Aroot --> outside_service__service_stripe
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph php_app___Aroot ["Symfony app library · website"]
    php_app___Aroot__assets["browser code assets"]
    php_app___Aroot__src["folder src"]
  end
  php_app___Aroot__assets -.-> php_app___Aroot__src
  php_app___Aroot__assets --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [browser code `assets`](@root/assets.md) · No description yet. · uses 2, used by 0

### Row 2

- [folder `src`](@root/src.md) · No description yet. · uses 0, used by 1
