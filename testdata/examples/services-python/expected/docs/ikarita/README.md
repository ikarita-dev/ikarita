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

- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- cron jobs of the server: no file of the repository declares them
- database packages that do not name their engine
  - [`no-engine/db.py:1`](../../no-engine/db.py#L1)
- entry points of frameworks with no pattern
- environment variables with a name that is not a fixed text
  - [`variables/settings.py:10`](../../variables/settings.py#L10)
- functions and classes that a signal, a plugin or a name in a string gives
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the database engine that the environment chooses: the map shows the default of the configuration
  - [`by-example/.env.example:2`](../../by-example/.env.example#L2)
  - [`django-choice/site/settings.py:3`](../../django-choice/site/settings.py#L3)
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

16 of 16 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Python program `by-address`](python-app/by~2daddress.md) · [`by-address/requirements.txt`](../../by-address/requirements.txt)
- [Python program `by-driver`](python-app/by~2ddriver.md) · [`by-driver/requirements.txt`](../../by-driver/requirements.txt)
- [Python program `by-example`](python-app/by~2dexample.md) · [`by-example/requirements.txt`](../../by-example/requirements.txt)
- [Django project `django-choice`](python-app/django~2dchoice.md) · [`django-choice/requirements.txt`](../../django-choice/requirements.txt)
- [Python program `no-engine`](python-app/no~2dengine.md) · [`no-engine/requirements.txt`](../../no-engine/requirements.txt)
- [Python scripts `plain`](python-app/plain.md) · [`plain/log.py`](../../plain/log.py)
- [Python program `variables`](python-app/variables.md) · [`variables/requirements.txt`](../../variables/requirements.txt)
- [Python file `by-address/db.py`](python-app/by~2daddress/db~2epy.md) · [`by-address/db.py`](../../by-address/db.py)
- [Python file `by-driver/db.py`](python-app/by~2ddriver/db~2epy.md) · [`by-driver/db.py`](../../by-driver/db.py)
- [Python file `by-example/db.py`](python-app/by~2dexample/db~2epy.md) · [`by-example/db.py`](../../by-example/db.py)
- [Django models `django-choice/site/models.py`](python-app/django~2dchoice/site/models~2epy.md) · [`django-choice/site/models.py`](../../django-choice/site/models.py)
- [Django settings `django-choice/site/settings.py`](python-app/django~2dchoice/site/settings~2epy.md) · [`django-choice/site/settings.py`](../../django-choice/site/settings.py)
- [Python file `no-engine/db.py`](python-app/no~2dengine/db~2epy.md) · [`no-engine/db.py`](../../no-engine/db.py)
- [Python file `plain/log.py`](python-app/plain/log~2epy.md) · [`plain/log.py`](../../plain/log.py)
- [Python file `variables/settings.py`](python-app/variables/settings~2epy.md) · [`variables/settings.py`](../../variables/settings.py)
- [Django app `django-choice/site`](python-app/django~2dchoice/site.md) · [`django-choice/site/models.py`](../../django-choice/site/models.py)

## The top of the repository

The top of the repository has 11 parts and 8 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [Python program `by-address`](python-app/by~2daddress.md) · No description yet. · uses 1, used by 0
- [Python program `by-driver`](python-app/by~2ddriver.md) · No description yet. · uses 1, used by 0
- [Python program `by-example`](python-app/by~2dexample.md) · No description yet. · uses 1, used by 0
- [Django project `django-choice`](python-app/django~2dchoice.md) · website · No description yet. · uses 1, used by 0
- [Python program `no-engine`](python-app/no~2dengine.md) · No description yet. · uses 2, used by 0
- [Python scripts `plain`](python-app/plain.md) · binary · No description yet. · uses 2, used by 0

### Row 2

- [Python program `variables`](python-app/variables.md) · No description yet. · uses 0, used by 0

### Row 3

- [MySQL database `MySQL`](data-store/database-mysql.md) · MySQL database. · uses 0, used by 2
- [PostgreSQL database `PostgreSQL`](data-store/database-postgresql.md) · PostgreSQL database. · uses 0, used by 3
- [SQLite database `SQLite`](data-store/database-sqlite.md) · SQLite database. · uses 0, used by 2

### Row 4

- [payment service `Stripe`](outside-service/service-stripe.md) · Payment service. · uses 0, used by 1
