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
- addresses whose host is not a fixed text
  - [`web/postcards/printer.py:25`](../../web/postcards/printer.py#L25)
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
- the path of a request, and the tables of a database, outside the FastAPI app

## Descriptions

2 of 8 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Flask app `cropper`](python-app/cropper.md) · [`cropper/requirements.txt`](../../cropper/requirements.txt)
- [folder `web/postcards`](python-app/web/postcards.md) · [`web/postcards/__init__.py`](../../web/postcards/__init__.py)

## The top of the repository

The top of the repository has 9 parts and 8 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [FastAPI app `web`](python-app/web.md) · website · Prints and sends postcards. · uses 8, used by 0

### Row 2

- [Flask app `cropper`](python-app/cropper.md) · website · No description yet. · uses 0, used by 1

### Row 3

- [AI service `OpenAI`](outside-service/service-openai.md) · AI service. · uses 0, used by 1
- [chat service `Telegram`](outside-service/service-telegram.md) · Chat service. · uses 0, used by 1
- [web address `api.card-printer.dev`](outside-service/web-address-card-printer.dev.md) · Web address. · uses 0, used by 1
- [web address `queue.fast-paper.dev`](outside-service/web-address-fast-paper.dev.md) · Web address. · uses 0, used by 1
- [web address `slow-mail.dev`](outside-service/web-address-slow-mail.dev.md) · Web address. · uses 0, used by 1
- [web address `models.small-lab.dev`](outside-service/web-address-small-lab.dev.md) · Web address. · uses 0, used by 1

### Row 4

- [web address `api.stamps-of-the-world.dev`](outside-service/web-address-stamps-of-the-world.dev.md) · Web address. · uses 0, used by 1
