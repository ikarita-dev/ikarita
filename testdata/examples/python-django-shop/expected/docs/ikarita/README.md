---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## Addresses to check

A page with the section "Addresses to check" names the addresses that can use its file: check them after a change of it. This list can miss an address. The map does not follow a call through the middleware of an app, a method of an object whose type the code does not say, or a function that a library calls.

## What the map did not look for

- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- functions and classes that a signal, a plugin or a name in a string gives
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tables that only a job or a command uses
- tests, examples, benchmarks and build scripts

## Descriptions

18 of 27 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [JavaScript file `assets/cart.js`](python-app/@root/assets/cart~2ejs.md) · [`assets/cart.js`](../../assets/cart.js)
- [browser code `assets`](python-app/@root/assets.md) · [`assets/cart.js`](../../assets/cart.js)
- [Python file `config/settings/dev.py`](python-app/@root/config/settings/dev~2epy.md) · [`config/settings/dev.py`](../../config/settings/dev.py)
- [Django URLs `config/urls.py`](python-app/@root/config/urls~2epy.md) · [`config/urls.py`](../../config/urls.py)
- [Django models `customers/models.py`](python-app/@root/customers/models~2epy.md) · [`customers/models.py`](../../customers/models.py)
- [Django URLs `docs/urls.py`](python-app/@root/docs/urls~2epy.md) · [`docs/urls.py`](../../docs/urls.py)
- [Django admin `orders/admin.py`](python-app/@root/orders/admin~2epy.md) · [`orders/admin.py`](../../orders/admin.py)
- [Python file `orders/apps.py`](python-app/@root/orders/apps~2epy.md) · [`orders/apps.py`](../../orders/apps.py)
- [Celery tasks `orders/tasks.py`](python-app/@root/orders/tasks~2epy.md) · [`orders/tasks.py`](../../orders/tasks.py)
- [Django URLs `orders/urls.py`](python-app/@root/orders/urls~2epy.md) · [`orders/urls.py`](../../orders/urls.py)
- [Django views `orders/views.py`](python-app/@root/orders/views~2epy.md) · [`orders/views.py`](../../orders/views.py)
- [folder `config`](python-app/@root/config.md) · [`config/__init__.py`](../../config/__init__.py)
- [Django settings `config/settings`](python-app/@root/config/settings.md) · [`config/settings/__init__.py`](../../config/settings/__init__.py)
- [Django app `customers`](python-app/@root/customers.md) · [`customers/__init__.py`](../../customers/__init__.py)
- [Django app `docs`](python-app/@root/docs.md) · [`docs/__init__.py`](../../docs/__init__.py)
- [Django app `orders`](python-app/@root/orders.md) · [`orders/__init__.py`](../../orders/__init__.py)
- [folder `orders/management`](python-app/@root/orders/management.md) · [`orders/management/commands/close_orders.py`](../../orders/management/commands/close_orders.py)
- [Django commands `orders/management/commands`](python-app/@root/orders/management/commands.md) · [`orders/management/commands/close_orders.py`](../../orders/management/commands/close_orders.py)

## The top of the repository

The top of the repository has 4 parts and 3 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  data_store__database_redis[("Redis database Redis")]
  python_app___Aroot("Django project shop · website")
  outside_service__service_stripe[/"payment service Stripe"/]
  python_app___Aroot --> data_store__database_postgresql
  python_app___Aroot --> data_store__database_redis
  python_app___Aroot --> outside_service__service_stripe
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [Django project `shop`](python-app/@root.md) · website · Orders and refunds for small sellers. · uses 3, used by 0

### Row 2

- [PostgreSQL database `PostgreSQL`](data-store/database-postgresql.md) · PostgreSQL database. · uses 0, used by 1
- [Redis database `Redis`](data-store/database-redis.md) · Redis database. · uses 0, used by 1

### Row 3

- [payment service `Stripe`](outside-service/service-stripe.md) · Payment service. · uses 0, used by 1
