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

In [Rails app `.`](ruby-app/@root.md):

- The way in: [routes `config/routes.rb`](ruby-app/@root/config/routes~2erb.md) · URLs: 22, 9 of them under /patients
- The code that answers: [Rails controllers `app/controllers`](ruby-app/@root/app/controllers.md)
- The data: [Rails models `app/models`](ruby-app/@root/app/models.md)
- The pages: [templates `app/views`](ruby-app/@root/app/views.md)

In [Rails engine `engines/reports`](ruby-app/engines-reports.md):

- The way in: [routes `engines/reports/config/routes.rb`](ruby-app/engines-reports/config/routes~2erb.md) · URLs: 2
- The code that answers: [Rails controllers `engines/reports/app/controllers`](ruby-app/engines-reports/app/controllers.md)
- The pages: [templates `engines/reports/app/views`](ruby-app/engines-reports/app/views.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that can use its file: check them after a change of it. An address that uses it only through a gem, or through an object that the code does not name, is not in this list.

## What the map did not look for

- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- constants that Ruby finds through an ancestor or by a name in a string
- database packages that do not name their engine
  - [`app/models/application_record.rb:1`](../../app/models/application_record.rb#L1)
- entry points of frameworks with no pattern
- inflection rules that the map cannot read
  - [`config/initializers/inflections.rb:4`](../../config/initializers/inflections.rb#L4)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- routes that a gem adds with a method
  - [`config/routes.rb:2`](../../config/routes.rb#L2)
- routes whose controller is not on the map
  - [`config/routes.rb:5`](../../config/routes.rb#L5)
- routes whose path is not a fixed text
  - [`config/routes.rb:32`](../../config/routes.rb#L32)
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the tables of a Rails app with no db/schema.rb and no db/structure.sql
  - [`config/application.rb`](../../config/application.rb)
- which code of a Rails app reads a table, and which code writes it

## Descriptions

18 of 38 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Ruby file `app/controllers/application_controller.rb`](ruby-app/@root/app/controllers/application_controller~2erb.md) · [`app/controllers/application_controller.rb`](../../app/controllers/application_controller.rb)
- [Ruby file `app/mailers/application_mailer.rb`](ruby-app/@root/app/mailers/application_mailer~2erb.md) · [`app/mailers/application_mailer.rb`](../../app/mailers/application_mailer.rb)
- [Ruby file `app/models/application_record.rb`](ruby-app/@root/app/models/application_record~2erb.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [Ruby file `engines/reports/lib/reports.rb`](ruby-app/engines-reports/lib/reports~2erb.md) · [`engines/reports/lib/reports.rb`](../../engines/reports/lib/reports.rb)
- [Ruby file `engines/reports/lib/reports/engine.rb`](ruby-app/engines-reports/lib/reports/engine~2erb.md) · [`engines/reports/lib/reports/engine.rb`](../../engines/reports/lib/reports/engine.rb)
- [folder `app`](ruby-app/@root/app.md) · [`app/controllers/admin/dashboard_controller.rb`](../../app/controllers/admin/dashboard_controller.rb)
- [Rails controllers `app/controllers`](ruby-app/@root/app/controllers.md) · [`app/controllers/admin/dashboard_controller.rb`](../../app/controllers/admin/dashboard_controller.rb)
- [folder `app/controllers/admin`](ruby-app/@root/app/controllers/admin.md) · [`app/controllers/admin/dashboard_controller.rb`](../../app/controllers/admin/dashboard_controller.rb)
- [folder `app/controllers/api`](ruby-app/@root/app/controllers/api.md) · [`app/controllers/api/v1/visits_controller.rb`](../../app/controllers/api/v1/visits_controller.rb)
- [folder `app/controllers/api/v1`](ruby-app/@root/app/controllers/api/v1.md) · [`app/controllers/api/v1/visits_controller.rb`](../../app/controllers/api/v1/visits_controller.rb)
- [Rails mailers `app/mailers`](ruby-app/@root/app/mailers.md) · [`app/mailers/application_mailer.rb`](../../app/mailers/application_mailer.rb)
- [Rails models `app/models`](ruby-app/@root/app/models.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [folder `app/models/billing`](ruby-app/@root/app/models/billing.md) · [`app/models/billing/invoice.rb`](../../app/models/billing/invoice.rb)
- [folder `engines/reports/app`](ruby-app/engines-reports/app.md) · [`engines/reports/app/controllers/reports/summaries_controller.rb`](../../engines/reports/app/controllers/reports/summaries_controller.rb)
- [Rails controllers `engines/reports/app/controllers`](ruby-app/engines-reports/app/controllers.md) · [`engines/reports/app/controllers/reports/summaries_controller.rb`](../../engines/reports/app/controllers/reports/summaries_controller.rb)
- [folder `engines/reports/app/controllers/reports`](ruby-app/engines-reports/app/controllers/reports.md) · [`engines/reports/app/controllers/reports/summaries_controller.rb`](../../engines/reports/app/controllers/reports/summaries_controller.rb)
- [folder `engines/reports/lib`](ruby-app/engines-reports/lib.md) · [`engines/reports/lib/reports.rb`](../../engines/reports/lib/reports.rb)
- [folder `engines/reports/lib/reports`](ruby-app/engines-reports/lib/reports.md) · [`engines/reports/lib/reports/engine.rb`](../../engines/reports/lib/reports/engine.rb)

## The top of the repository

The top of the repository has 3 parts and 2 relations.

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]
  ruby_app___Aroot("Rails app . · website")
  ruby_app__engines_reports("Rails engine engines/reports · library")
  ruby_app___Aroot --> data_store__database_redis
  ruby_app___Aroot --> ruby_app__engines_reports
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Rails app `.`](ruby-app/@root.md) · website · The clinic: patients, appointments and the notes of the staff. · uses 2, used by 0

### Row 2

- [Rails engine `engines/reports`](ruby-app/engines-reports.md) · library · The monthly reports of the clinic. · uses 0, used by 1

### Row 3

- [Redis database `Redis`](data-store/database-redis.md) · Redis database. · uses 0, used by 1
