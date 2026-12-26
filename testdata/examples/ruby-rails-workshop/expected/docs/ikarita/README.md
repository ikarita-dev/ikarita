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

- The way in: [routes `config/routes.rb`](ruby-app/@root/config/routes~2erb.md) · URLs: 27, 7 of them under /repairs
- The code that answers: [Rails controllers `app/controllers`](ruby-app/@root/app/controllers.md)
- The data: [Rails models `app/models`](ruby-app/@root/app/models.md)
- The pages: [templates `app/views`](ruby-app/@root/app/views.md)
- The files for the browser: [browser code `app/javascript`](ruby-app/@root/app/javascript.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that can use its file: check them after a change of it. An address that uses it only through a gem, or through an object that the code does not name, is not in this list.

## What the map did not look for

- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- constants that Ruby finds through an ancestor or by a name in a string
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

8 of 37 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [browser code `app/javascript`](ruby-app/@root/app/javascript.md) · [`app/javascript/application.js`](../../app/javascript/application.js)
- [folder `app`](ruby-app/@root/app.md) · [`app/controllers/application_controller.rb`](../../app/controllers/application_controller.rb)
- [Rails controllers `app/controllers`](ruby-app/@root/app/controllers.md) · [`app/controllers/application_controller.rb`](../../app/controllers/application_controller.rb)
- [view helpers `app/helpers`](ruby-app/@root/app/helpers.md) · [`app/helpers/application_helper.rb`](../../app/helpers/application_helper.rb)
- [Rails jobs `app/jobs`](ruby-app/@root/app/jobs.md) · [`app/jobs/application_job.rb`](../../app/jobs/application_job.rb)
- [Rails mailers `app/mailers`](ruby-app/@root/app/mailers.md) · [`app/mailers/application_mailer.rb`](../../app/mailers/application_mailer.rb)
- [Rails models `app/models`](ruby-app/@root/app/models.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [folder `app/services`](ruby-app/@root/app/services.md) · [`app/services/take_payment.rb`](../../app/services/take_payment.rb)

## The top of the repository

The top of the repository has 5 parts and 4 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  job__recurring_task_collection_Ureminder>"recurring task collection_reminder"]
  ruby_app___Aroot("Rails app . · website")
  outside_service__service_smtp[/"e-mail server SMTP"/]
  outside_service__service_stripe[/"payment service Stripe"/]
  job__recurring_task_collection_Ureminder --> ruby_app___Aroot
  ruby_app___Aroot --> data_store__database_postgresql
  ruby_app___Aroot --> outside_service__service_smtp
  ruby_app___Aroot --> outside_service__service_stripe
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows. The jobs are in the first rows.

### Row 1

- [recurring task `collection_reminder`](job/recurring-task-collection_reminder.md) · Recurring task. · uses 1, used by 0

### Row 2

- [Rails app `.`](ruby-app/@root.md) · website · A bike workshop: the staff follow each repair from the counter to the payment. · uses 3, used by 1

### Row 3

- [PostgreSQL database `PostgreSQL`](data-store/database-postgresql.md) · PostgreSQL database. · uses 0, used by 1

### Row 4

- [e-mail server `SMTP`](outside-service/service-smtp.md) · E-mail server. · uses 0, used by 1
- [payment service `Stripe`](outside-service/service-stripe.md) · Payment service. · uses 0, used by 1
