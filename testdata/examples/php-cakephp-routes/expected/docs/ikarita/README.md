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
- calls through a trait
- classes and functions that a service container, a facade, a hook or a name in a string gives
- commands with a name that is not a fixed text
  - [`src/Command/SecretCommand.php:8`](../../src/Command/SecretCommand.php#L8)
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- routes whose controller is not on the map
  - [`config/routes.php:31`](../../config/routes.php#L31)
- routes whose path is not a fixed text
  - [`config/routes.php:30`](../../config/routes.php#L30)
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the content of Blade, Twig and PHP templates
- the difference between a read and a write
- views with a name that is not a fixed text
  - [`src/Controller/PagesController.php:10`](../../src/Controller/PagesController.php#L10)

## Descriptions

33 of 36 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [settings `config`](php-app/@root/config.md) · [`config/routes.php`](../../config/routes.php)
- [JavaScript file `assets/beds.js`](php-app/@root/assets/beds~2ejs.md) · [`assets/beds.js`](../../assets/beds.js)
- [browser code `assets`](php-app/@root/assets.md) · [`assets/beds.js`](../../assets/beds.js)
- [PHP file `plugins/Seeds/src/Command/SortCommand.php`](php-app/@root/plugins/+s+eeds/src/+c+ommand/+s+ort+c+ommand~2ephp.md) · [`plugins/Seeds/src/Command/SortCommand.php`](../../plugins/Seeds/src/Command/SortCommand.php)
- [PHP file `plugins/Seeds/src/Controller/PacketsController.php`](php-app/@root/plugins/+s+eeds/src/+c+ontroller/+p+ackets+c+ontroller~2ephp.md) · [`plugins/Seeds/src/Controller/PacketsController.php`](../../plugins/Seeds/src/Controller/PacketsController.php)
- [PHP file `plugins/Seeds/src/SeedsPlugin.php`](php-app/@root/plugins/+s+eeds/src/+s+eeds+p+lugin~2ephp.md) · [`plugins/Seeds/src/SeedsPlugin.php`](../../plugins/Seeds/src/SeedsPlugin.php)
- [PHP file `src/Application.php`](php-app/@root/src/+a+pplication~2ephp.md) · [`src/Application.php`](../../src/Application.php)
- [PHP file `src/Command/CountHarvestsCommand.php`](php-app/@root/src/+c+ommand/+c+ount+h+arvests+c+ommand~2ephp.md) · [`src/Command/CountHarvestsCommand.php`](../../src/Command/CountHarvestsCommand.php)
- [PHP file `src/Command/SeasonCommand.php`](php-app/@root/src/+c+ommand/+s+eason+c+ommand~2ephp.md) · [`src/Command/SeasonCommand.php`](../../src/Command/SeasonCommand.php)
- [PHP file `src/Command/SecretCommand.php`](php-app/@root/src/+c+ommand/+s+ecret+c+ommand~2ephp.md) · [`src/Command/SecretCommand.php`](../../src/Command/SecretCommand.php)
- [PHP file `src/Controller/Admin/DashboardController.php`](php-app/@root/src/+c+ontroller/+a+dmin/+d+ashboard+c+ontroller~2ephp.md) · [`src/Controller/Admin/DashboardController.php`](../../src/Controller/Admin/DashboardController.php)
- [PHP file `src/Controller/Admin/Logs/EntriesController.php`](php-app/@root/src/+c+ontroller/+a+dmin/+l+ogs/+e+ntries+c+ontroller~2ephp.md) · [`src/Controller/Admin/Logs/EntriesController.php`](../../src/Controller/Admin/Logs/EntriesController.php)
- [PHP file `src/Controller/Api/HarvestsController.php`](php-app/@root/src/+c+ontroller/+a+pi/+h+arvests+c+ontroller~2ephp.md) · [`src/Controller/Api/HarvestsController.php`](../../src/Controller/Api/HarvestsController.php)
- [PHP file `src/Controller/AppController.php`](php-app/@root/src/+c+ontroller/+a+pp+c+ontroller~2ephp.md) · [`src/Controller/AppController.php`](../../src/Controller/AppController.php)
- [PHP file `src/Controller/PagesController.php`](php-app/@root/src/+c+ontroller/+p+ages+c+ontroller~2ephp.md) · [`src/Controller/PagesController.php`](../../src/Controller/PagesController.php)
- [PHP file `src/Mailer/BedMailer.php`](php-app/@root/src/+m+ailer/+b+ed+m+ailer~2ephp.md) · [`src/Mailer/BedMailer.php`](../../src/Mailer/BedMailer.php)
- [CakePHP plugins `plugins`](php-app/@root/plugins.md) · [`plugins/Seeds/src/Command/SortCommand.php`](../../plugins/Seeds/src/Command/SortCommand.php)
- [folder `plugins/Seeds`](php-app/@root/plugins/+s+eeds.md) · [`plugins/Seeds/src/Command/SortCommand.php`](../../plugins/Seeds/src/Command/SortCommand.php)
- [folder `plugins/Seeds/src`](php-app/@root/plugins/+s+eeds/src.md) · [`plugins/Seeds/src/Command/SortCommand.php`](../../plugins/Seeds/src/Command/SortCommand.php)
- [folder `plugins/Seeds/src/Command`](php-app/@root/plugins/+s+eeds/src/+c+ommand.md) · [`plugins/Seeds/src/Command/SortCommand.php`](../../plugins/Seeds/src/Command/SortCommand.php)
- [folder `plugins/Seeds/src/Controller`](php-app/@root/plugins/+s+eeds/src/+c+ontroller.md) · [`plugins/Seeds/src/Controller/PacketsController.php`](../../plugins/Seeds/src/Controller/PacketsController.php)
- [folder `src`](php-app/@root/src.md) · [`src/Application.php`](../../src/Application.php)
- [CakePHP commands `src/Command`](php-app/@root/src/+c+ommand.md) · [`src/Command/CountHarvestsCommand.php`](../../src/Command/CountHarvestsCommand.php)
- [CakePHP controllers `src/Controller`](php-app/@root/src/+c+ontroller.md) · [`src/Controller/Admin/DashboardController.php`](../../src/Controller/Admin/DashboardController.php)
- [folder `src/Controller/Admin`](php-app/@root/src/+c+ontroller/+a+dmin.md) · [`src/Controller/Admin/DashboardController.php`](../../src/Controller/Admin/DashboardController.php)
- [folder `src/Controller/Admin/Logs`](php-app/@root/src/+c+ontroller/+a+dmin/+l+ogs.md) · [`src/Controller/Admin/Logs/EntriesController.php`](../../src/Controller/Admin/Logs/EntriesController.php)
- [folder `src/Controller/Api`](php-app/@root/src/+c+ontroller/+a+pi.md) · [`src/Controller/Api/HarvestsController.php`](../../src/Controller/Api/HarvestsController.php)
- [CakePHP mailers `src/Mailer`](php-app/@root/src/+m+ailer.md) · [`src/Mailer/BedMailer.php`](../../src/Mailer/BedMailer.php)
- [templates `plugins/Seeds/templates`](php-app/@root/plugins/+s+eeds/templates.md) · [`plugins/Seeds/templates/Packets/index.php`](../../plugins/Seeds/templates/Packets/index.php)
- [templates `plugins/Seeds/templates/Packets`](php-app/@root/plugins/+s+eeds/templates/+p+ackets.md) · [`plugins/Seeds/templates/Packets/index.php`](../../plugins/Seeds/templates/Packets/index.php)
- [templates `templates`](php-app/@root/templates.md) · [`templates/Admin/Dashboard/index.php`](../../templates/Admin/Dashboard/index.php)
- [templates `templates/Admin`](php-app/@root/templates/+a+dmin.md) · [`templates/Admin/Dashboard/index.php`](../../templates/Admin/Dashboard/index.php)
- [templates `templates/email`](php-app/@root/templates/email.md) · [`templates/email/html/bed_free.php`](../../templates/email/html/bed_free.php)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  php_app___Aroot("CakePHP app garden · website")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [CakePHP app `garden`](php-app/@root.md) · website · The beds and the harvests of a shared garden. · uses 0, used by 0
