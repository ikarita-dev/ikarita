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
- addresses whose host is not a fixed text
  - [`travel/app/Services/Weather.php:17`](../../travel/app/Services/Weather.php#L17)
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
  - [`travel/composer.json`](../../travel/composer.json)

## Descriptions

5 of 10 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Symfony app `desk`](php-app/desk.md) · [`desk/composer.json`](../../desk/composer.json)
- [PHP file `travel/app/Services/Weather.php`](php-app/travel/app/+s+ervices/+w+eather~2ephp.md) · [`travel/app/Services/Weather.php`](../../travel/app/Services/Weather.php)
- [folder `desk/src`](php-app/desk/src.md) · [`desk/src/Pay.php`](../../desk/src/Pay.php)
- [folder `travel/app`](php-app/travel/app.md) · [`travel/app/Services/Answers.php`](../../travel/app/Services/Answers.php)
- [folder `travel/app/Services`](php-app/travel/app/+s+ervices.md) · [`travel/app/Services/Answers.php`](../../travel/app/Services/Answers.php)

## The top of the repository

The top of the repository has 8 parts and 6 relations.

```mermaid
flowchart TB
  js_app__guide("Node.js program guide")
  php_app__desk("Symfony app desk · website")
  php_app__travel("Laravel app travel · website")
  outside_service__service_github[/"code hosting service GitHub"/]
  outside_service__service_google[/"cloud service Google APIs"/]
  outside_service__service_openai[/"AI service OpenAI"/]
  outside_service__service_stripe[/"payment service Stripe"/]
  outside_service__web_address_acme_Dio[/"web address weather.acme.io"/]
  php_app__desk -.-> outside_service__service_github
  php_app__desk -.-> outside_service__service_stripe
  php_app__travel -.-> js_app__guide
  php_app__travel -.-> outside_service__service_google
  php_app__travel -.-> outside_service__service_openai
  php_app__travel -.-> outside_service__web_address_acme_Dio
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [Symfony app `desk`](php-app/desk.md) · website · No description yet. · uses 2, used by 0
- [Laravel app `travel`](php-app/travel.md) · website · The trips of a small travel shop. · uses 4, used by 0

### Row 2

- [Node.js program `guide`](js-app/guide.md) · The guide of each town, as a small web server. · uses 0, used by 1

### Row 3

- [code hosting service `GitHub`](outside-service/service-github.md) · Code hosting service. · uses 0, used by 1
- [cloud service `Google APIs`](outside-service/service-google.md) · Cloud service. · uses 0, used by 1
- [AI service `OpenAI`](outside-service/service-openai.md) · AI service. · uses 0, used by 1
- [payment service `Stripe`](outside-service/service-stripe.md) · Payment service. · uses 0, used by 1
- [web address `weather.acme.io`](outside-service/web-address-acme.io.md) · Web address. · uses 0, used by 1
