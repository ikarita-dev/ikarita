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

In [Laravel app `bookings`](php-app/@root.md):

- The files for the browser: [static folder `public`](php-app/@root/public.md)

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
  - [`composer.json`](../../composer.json)

## Descriptions

12 of 15 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [JavaScript file `chat/server.js`](js-app/chat/server~2ejs.md) · [`chat/server.js`](../../chat/server.js)
- [JavaScript file `public/js/menu.js`](php-app/@root/public/js/menu~2ejs.md) · [`public/js/menu.js`](../../public/js/menu.js)
- [JavaScript file `public/libs/picker/picker.js`](php-app/@root/public/libs/picker/picker~2ejs.md) · [`public/libs/picker/picker.js`](../../public/libs/picker/picker.js)
- [JavaScript file `resources/js/app.js`](php-app/@root/resources/js/app~2ejs.md) · [`resources/js/app.js`](../../resources/js/app.js)
- [JavaScript file `resources/js/calendar.js`](php-app/@root/resources/js/calendar~2ejs.md) · [`resources/js/calendar.js`](../../resources/js/calendar.js)
- [folder `public/js`](php-app/@root/public/js.md) · [`public/js/menu.js`](../../public/js/menu.js)
- [folder `public/libs`](php-app/@root/public/libs.md) · [`public/libs/picker/picker.js`](../../public/libs/picker/picker.js)
- [folder `public/libs/picker`](php-app/@root/public/libs/picker.md) · [`public/libs/picker/picker.js`](../../public/libs/picker/picker.js)
- [folder `resources`](php-app/@root/resources.md) · [`resources/js/app.js`](../../resources/js/app.js)
- [browser code `resources/js`](php-app/@root/resources/js.md) · [`resources/js/app.js`](../../resources/js/app.js)
- [folder `app`](php-app/@root/app.md) · [`app/Models/Room.php`](../../app/Models/Room.php)
- [Eloquent models `app/Models`](php-app/@root/app/+m+odels.md) · [`app/Models/Room.php`](../../app/Models/Room.php)

## The top of the repository

The top of the repository has 2 parts and 0 relations.

```mermaid
flowchart TB
  js_app__chat("Node.js program chat")
  php_app___Aroot("Laravel app bookings · website")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Node.js program `chat`](js-app/chat.md) · Sends the messages of a guest to the reception. · uses 0, used by 0
- [Laravel app `bookings`](php-app/@root.md) · website · Rooms and bookings of a small hotel. · uses 0, used by 0
