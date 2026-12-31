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

In [Laravel app `harbour-tours`](php-app/@root.md):

- The way in: [routes `routes`](php-app/@root/routes.md) · URLs: 4, 3 of them under /tours
- The code that answers: [Livewire components `app/Http/Livewire`](php-app/@root/app/+h+ttp/+l+ivewire.md)
- The data: [Eloquent models `app/Models`](php-app/@root/app/+m+odels.md)
- The pages: [templates `resources/views`](php-app/@root/resources-views.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that use its file: check them after a change of it. An address that uses it only through a relation of another model, an event, a queue or a facade is not in this list. For Livewire, it can also miss an address: the map does not read the PHP code in a Blade file, a component name that the code makes, the layout of a component, or a component whose class and Blade file both have code.

## What the map did not look for

- PHP code in configuration files
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- classes and functions that a service container, a facade, a hook or a name in a string gives
- cron jobs of the server: no file of the repository declares them
- database packages that do not name their engine
  - [`app/Models/Boat.php:5`](../../app/Models/Boat.php#L5)
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tables with no model that only a job or a command uses
- tests, examples, benchmarks and build scripts
- the content of Blade, Twig and PHP templates

## Descriptions

12 of 13 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [PHP file `app/Http/Livewire/Boats/Departures.php`](php-app/@root/app/+h+ttp/+l+ivewire/+b+oats/+d+epartures~2ephp.md) · [`app/Http/Livewire/Boats/Departures.php`](../../app/Http/Livewire/Boats/Departures.php)
- [PHP file `app/Http/Livewire/Tours/Change.php`](php-app/@root/app/+h+ttp/+l+ivewire/+t+ours/+c+hange~2ephp.md) · [`app/Http/Livewire/Tours/Change.php`](../../app/Http/Livewire/Tours/Change.php)
- [PHP file `app/Http/Livewire/Tours/Create.php`](php-app/@root/app/+h+ttp/+l+ivewire/+t+ours/+c+reate~2ephp.md) · [`app/Http/Livewire/Tours/Create.php`](../../app/Http/Livewire/Tours/Create.php)
- [PHP file `app/Http/Livewire/Tours/Overview.php`](php-app/@root/app/+h+ttp/+l+ivewire/+t+ours/+o+verview~2ephp.md) · [`app/Http/Livewire/Tours/Overview.php`](../../app/Http/Livewire/Tours/Overview.php)
- [PHP file `app/Models/Boat.php`](php-app/@root/app/+m+odels/+b+oat~2ephp.md) · [`app/Models/Boat.php`](../../app/Models/Boat.php)
- [PHP file `app/Models/Tour.php`](php-app/@root/app/+m+odels/+t+our~2ephp.md) · [`app/Models/Tour.php`](../../app/Models/Tour.php)
- [folder `app`](php-app/@root/app.md) · [`app/Http/Livewire/Boats/Departures.php`](../../app/Http/Livewire/Boats/Departures.php)
- [folder `app/Http`](php-app/@root/app/+h+ttp.md) · [`app/Http/Livewire/Boats/Departures.php`](../../app/Http/Livewire/Boats/Departures.php)
- [Livewire components `app/Http/Livewire`](php-app/@root/app/+h+ttp/+l+ivewire.md) · [`app/Http/Livewire/Boats/Departures.php`](../../app/Http/Livewire/Boats/Departures.php)
- [folder `app/Http/Livewire/Boats`](php-app/@root/app/+h+ttp/+l+ivewire/+b+oats.md) · [`app/Http/Livewire/Boats/Departures.php`](../../app/Http/Livewire/Boats/Departures.php)
- [folder `app/Http/Livewire/Tours`](php-app/@root/app/+h+ttp/+l+ivewire/+t+ours.md) · [`app/Http/Livewire/Tours/Change.php`](../../app/Http/Livewire/Tours/Change.php)
- [Eloquent models `app/Models`](php-app/@root/app/+m+odels.md) · [`app/Models/Boat.php`](../../app/Models/Boat.php)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  php_app___Aroot("Laravel app harbour-tours · website")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Laravel app `harbour-tours`](php-app/@root.md) · website · A small shop for boat tours, with forms of Livewire 2. · uses 0, used by 0
