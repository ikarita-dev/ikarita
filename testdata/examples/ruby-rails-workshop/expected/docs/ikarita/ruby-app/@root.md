---
type: Part
title: "Rails app ."
description: "A bike workshop: the staff follow each repair from the counter to the payment."
x-ikarita-format: "1"
---

[Map](../README.md) › Rails app `.`

# Rails app `.`

- Kind: Rails app
- Output: website
- Code: [`config/application.rb`](../../../config/application.rb)
- Tags: `rails`, `stimulus-rails`, `turbo-rails`
- Module: `Workshop`

## What it does

> A bike workshop: the staff follow each repair from the counter to the payment.

Not on the map: 2 tests, 8 scripts.

## Entry points and pages

- REST `DELETE /session` · [Ruby file `app/controllers/sessions_controller.rb`](@root/app/controllers/sessions_controller~2erb.md) · [`app/controllers/sessions_controller.rb:22`](../../../app/controllers/sessions_controller.rb#L22)
- REST `GET /` · [Ruby file `app/controllers/repairs_controller.rb`](@root/app/controllers/repairs_controller~2erb.md) · [`app/controllers/repairs_controller.rb:5`](../../../app/controllers/repairs_controller.rb#L5)
- REST `GET /bikes` · [Ruby file `app/controllers/bikes_controller.rb`](@root/app/controllers/bikes_controller~2erb.md) · [`app/controllers/bikes_controller.rb:5`](../../../app/controllers/bikes_controller.rb#L5)
- REST `GET /bikes/:id` · [Ruby file `app/controllers/bikes_controller.rb`](@root/app/controllers/bikes_controller~2erb.md) · [`app/controllers/bikes_controller.rb:9`](../../../app/controllers/bikes_controller.rb#L9)
- REST `GET /bikes/:id/edit` · [Ruby file `app/controllers/bikes_controller.rb`](@root/app/controllers/bikes_controller~2erb.md) · [`app/controllers/bikes_controller.rb:17`](../../../app/controllers/bikes_controller.rb#L17)
- REST `GET /customers` · [Ruby file `app/controllers/customers_controller.rb`](@root/app/controllers/customers_controller~2erb.md) · [`app/controllers/customers_controller.rb:5`](../../../app/controllers/customers_controller.rb#L5)
- REST `GET /customers/:customer_id/bikes/new` · [Ruby file `app/controllers/bikes_controller.rb`](@root/app/controllers/bikes_controller~2erb.md) · [`app/controllers/bikes_controller.rb:13`](../../../app/controllers/bikes_controller.rb#L13)
- REST `GET /customers/:id` · [Ruby file `app/controllers/customers_controller.rb`](@root/app/controllers/customers_controller~2erb.md) · [`app/controllers/customers_controller.rb:9`](../../../app/controllers/customers_controller.rb#L9)
- REST `GET /customers/:id/edit` · [Ruby file `app/controllers/customers_controller.rb`](@root/app/controllers/customers_controller~2erb.md) · [`app/controllers/customers_controller.rb:17`](../../../app/controllers/customers_controller.rb#L17)
- REST `GET /customers/new` · [Ruby file `app/controllers/customers_controller.rb`](@root/app/controllers/customers_controller~2erb.md) · [`app/controllers/customers_controller.rb:13`](../../../app/controllers/customers_controller.rb#L13)
- REST `GET /invoices` · [Ruby file `app/controllers/invoices_controller.rb`](@root/app/controllers/invoices_controller~2erb.md) · [`app/controllers/invoices_controller.rb:5`](../../../app/controllers/invoices_controller.rb#L5)
- REST `GET /invoices/:id` · [Ruby file `app/controllers/invoices_controller.rb`](@root/app/controllers/invoices_controller~2erb.md) · [`app/controllers/invoices_controller.rb:9`](../../../app/controllers/invoices_controller.rb#L9)
- REST `GET /invoices/:id/paid` · [Ruby file `app/controllers/invoices_controller.rb`](@root/app/controllers/invoices_controller~2erb.md) · [`app/controllers/invoices_controller.rb:27`](../../../app/controllers/invoices_controller.rb#L27)
- REST `GET /parts` · [Ruby file `app/controllers/parts_controller.rb`](@root/app/controllers/parts_controller~2erb.md) · [`app/controllers/parts_controller.rb:5`](../../../app/controllers/parts_controller.rb#L5)
- REST `GET /parts/:id/edit` · [Ruby file `app/controllers/parts_controller.rb`](@root/app/controllers/parts_controller~2erb.md) · [`app/controllers/parts_controller.rb:13`](../../../app/controllers/parts_controller.rb#L13)
- REST `GET /parts/new` · [Ruby file `app/controllers/parts_controller.rb`](@root/app/controllers/parts_controller~2erb.md) · [`app/controllers/parts_controller.rb:9`](../../../app/controllers/parts_controller.rb#L9)
- REST `GET /repairs` · [Ruby file `app/controllers/repairs_controller.rb`](@root/app/controllers/repairs_controller~2erb.md) · [`app/controllers/repairs_controller.rb:5`](../../../app/controllers/repairs_controller.rb#L5)
- REST `GET /repairs/:id` · [Ruby file `app/controllers/repairs_controller.rb`](@root/app/controllers/repairs_controller~2erb.md) · [`app/controllers/repairs_controller.rb:9`](../../../app/controllers/repairs_controller.rb#L9)
- REST `GET /repairs/:id/edit` · [Ruby file `app/controllers/repairs_controller.rb`](@root/app/controllers/repairs_controller~2erb.md) · [`app/controllers/repairs_controller.rb:16`](../../../app/controllers/repairs_controller.rb#L16)
- REST `GET /repairs/new` · [Ruby file `app/controllers/repairs_controller.rb`](@root/app/controllers/repairs_controller~2erb.md) · [`app/controllers/repairs_controller.rb:12`](../../../app/controllers/repairs_controller.rb#L12)
- REST `GET /session/new` · [Ruby file `app/controllers/sessions_controller.rb`](@root/app/controllers/sessions_controller~2erb.md) · [`app/controllers/sessions_controller.rb:6`](../../../app/controllers/sessions_controller.rb#L6)
- REST `PATCH /bikes/:id` · [Ruby file `app/controllers/bikes_controller.rb`](@root/app/controllers/bikes_controller~2erb.md) · [`app/controllers/bikes_controller.rb:30`](../../../app/controllers/bikes_controller.rb#L30)
- REST `PATCH /customers/:id` · [Ruby file `app/controllers/customers_controller.rb`](@root/app/controllers/customers_controller~2erb.md) · [`app/controllers/customers_controller.rb:30`](../../../app/controllers/customers_controller.rb#L30)
- REST `PATCH /parts/:id` · [Ruby file `app/controllers/parts_controller.rb`](@root/app/controllers/parts_controller~2erb.md) · [`app/controllers/parts_controller.rb:26`](../../../app/controllers/parts_controller.rb#L26)
- REST `PATCH /repairs/:id` · [Ruby file `app/controllers/repairs_controller.rb`](@root/app/controllers/repairs_controller~2erb.md) · [`app/controllers/repairs_controller.rb:29`](../../../app/controllers/repairs_controller.rb#L29)
- REST `PATCH /repairs/:id/collect` · [Ruby file `app/controllers/repairs_controller.rb`](@root/app/controllers/repairs_controller~2erb.md) · [`app/controllers/repairs_controller.rb:43`](../../../app/controllers/repairs_controller.rb#L43)
- REST `PATCH /repairs/:id/finish` · [Ruby file `app/controllers/repairs_controller.rb`](@root/app/controllers/repairs_controller~2erb.md) · [`app/controllers/repairs_controller.rb:37`](../../../app/controllers/repairs_controller.rb#L37)
- REST `POST /customers` · [Ruby file `app/controllers/customers_controller.rb`](@root/app/controllers/customers_controller~2erb.md) · [`app/controllers/customers_controller.rb:20`](../../../app/controllers/customers_controller.rb#L20)
- REST `POST /customers/:customer_id/bikes` · [Ruby file `app/controllers/bikes_controller.rb`](@root/app/controllers/bikes_controller~2erb.md) · [`app/controllers/bikes_controller.rb:20`](../../../app/controllers/bikes_controller.rb#L20)
- REST `POST /invoices/:id/pay` · [Ruby file `app/controllers/invoices_controller.rb`](@root/app/controllers/invoices_controller~2erb.md) · [`app/controllers/invoices_controller.rb:19`](../../../app/controllers/invoices_controller.rb#L19)
- REST `POST /parts` · [Ruby file `app/controllers/parts_controller.rb`](@root/app/controllers/parts_controller~2erb.md) · [`app/controllers/parts_controller.rb:16`](../../../app/controllers/parts_controller.rb#L16)
- REST `POST /repairs` · [Ruby file `app/controllers/repairs_controller.rb`](@root/app/controllers/repairs_controller~2erb.md) · [`app/controllers/repairs_controller.rb:19`](../../../app/controllers/repairs_controller.rb#L19)
- REST `POST /repairs/:repair_id/invoice` · [Ruby file `app/controllers/invoices_controller.rb`](@root/app/controllers/invoices_controller~2erb.md) · [`app/controllers/invoices_controller.rb:12`](../../../app/controllers/invoices_controller.rb#L12)
- REST `POST /session` · [Ruby file `app/controllers/sessions_controller.rb`](@root/app/controllers/sessions_controller~2erb.md) · [`app/controllers/sessions_controller.rb:9`](../../../app/controllers/sessions_controller.rb#L9)
- REST `PUT /bikes/:id` · [Ruby file `app/controllers/bikes_controller.rb`](@root/app/controllers/bikes_controller~2erb.md) · [`app/controllers/bikes_controller.rb:30`](../../../app/controllers/bikes_controller.rb#L30)
- REST `PUT /customers/:id` · [Ruby file `app/controllers/customers_controller.rb`](@root/app/controllers/customers_controller~2erb.md) · [`app/controllers/customers_controller.rb:30`](../../../app/controllers/customers_controller.rb#L30)
- REST `PUT /parts/:id` · [Ruby file `app/controllers/parts_controller.rb`](@root/app/controllers/parts_controller~2erb.md) · [`app/controllers/parts_controller.rb:26`](../../../app/controllers/parts_controller.rb#L26)
- REST `PUT /repairs/:id` · [Ruby file `app/controllers/repairs_controller.rb`](@root/app/controllers/repairs_controller~2erb.md) · [`app/controllers/repairs_controller.rb:29`](../../../app/controllers/repairs_controller.rb#L29)
- Page `bikes/edit.html.erb` · [Ruby file `app/controllers/bikes_controller.rb`](@root/app/controllers/bikes_controller~2erb.md) · [`app/views/bikes/edit.html.erb`](../../../app/views/bikes/edit.html.erb)
- Page `bikes/index.html.erb` · [Ruby file `app/controllers/bikes_controller.rb`](@root/app/controllers/bikes_controller~2erb.md) · [`app/views/bikes/index.html.erb`](../../../app/views/bikes/index.html.erb)
- Page `bikes/new.html.erb` · [Ruby file `app/controllers/bikes_controller.rb`](@root/app/controllers/bikes_controller~2erb.md) · [`app/views/bikes/new.html.erb`](../../../app/views/bikes/new.html.erb)
- Page `bikes/show.html.erb` · [Ruby file `app/controllers/bikes_controller.rb`](@root/app/controllers/bikes_controller~2erb.md) · [`app/views/bikes/show.html.erb`](../../../app/views/bikes/show.html.erb)
- Page `customers/edit.html.erb` · [Ruby file `app/controllers/customers_controller.rb`](@root/app/controllers/customers_controller~2erb.md) · [`app/views/customers/edit.html.erb`](../../../app/views/customers/edit.html.erb)
- Page `customers/index.html.erb` · [Ruby file `app/controllers/customers_controller.rb`](@root/app/controllers/customers_controller~2erb.md) · [`app/views/customers/index.html.erb`](../../../app/views/customers/index.html.erb)
- Page `customers/new.html.erb` · [Ruby file `app/controllers/customers_controller.rb`](@root/app/controllers/customers_controller~2erb.md) · [`app/views/customers/new.html.erb`](../../../app/views/customers/new.html.erb)
- Page `customers/show.html.erb` · [Ruby file `app/controllers/customers_controller.rb`](@root/app/controllers/customers_controller~2erb.md) · [`app/views/customers/show.html.erb`](../../../app/views/customers/show.html.erb)
- Page `invoice_mailer/issued.html.erb` · [Ruby file `app/mailers/invoice_mailer.rb`](@root/app/mailers/invoice_mailer~2erb.md) · [`app/views/invoice_mailer/issued.html.erb`](../../../app/views/invoice_mailer/issued.html.erb)
- Page `invoices/index.html.erb` · [Ruby file `app/controllers/invoices_controller.rb`](@root/app/controllers/invoices_controller~2erb.md) · [`app/views/invoices/index.html.erb`](../../../app/views/invoices/index.html.erb)
- Page `invoices/show.html.erb` · [Ruby file `app/controllers/invoices_controller.rb`](@root/app/controllers/invoices_controller~2erb.md) · [`app/views/invoices/show.html.erb`](../../../app/views/invoices/show.html.erb)
- Page `parts/edit.html.erb` · [Ruby file `app/controllers/parts_controller.rb`](@root/app/controllers/parts_controller~2erb.md) · [`app/views/parts/edit.html.erb`](../../../app/views/parts/edit.html.erb)
- Page `parts/index.html.erb` · [Ruby file `app/controllers/parts_controller.rb`](@root/app/controllers/parts_controller~2erb.md) · [`app/views/parts/index.html.erb`](../../../app/views/parts/index.html.erb)
- Page `parts/new.html.erb` · [Ruby file `app/controllers/parts_controller.rb`](@root/app/controllers/parts_controller~2erb.md) · [`app/views/parts/new.html.erb`](../../../app/views/parts/new.html.erb)
- Page `repair_mailer/ready.html.erb` · [Ruby file `app/mailers/repair_mailer.rb`](@root/app/mailers/repair_mailer~2erb.md) · [`app/views/repair_mailer/ready.html.erb`](../../../app/views/repair_mailer/ready.html.erb)
- Page `repair_mailer/reminder.html.erb` · [Ruby file `app/mailers/repair_mailer.rb`](@root/app/mailers/repair_mailer~2erb.md) · [`app/views/repair_mailer/reminder.html.erb`](../../../app/views/repair_mailer/reminder.html.erb)
- Page `repairs/edit.html.erb` · [Ruby file `app/controllers/repairs_controller.rb`](@root/app/controllers/repairs_controller~2erb.md) · [`app/views/repairs/edit.html.erb`](../../../app/views/repairs/edit.html.erb)
- Page `repairs/index.html.erb` · [Ruby file `app/controllers/repairs_controller.rb`](@root/app/controllers/repairs_controller~2erb.md) · [`app/views/repairs/index.html.erb`](../../../app/views/repairs/index.html.erb)
- Page `repairs/new.html.erb` · [Ruby file `app/controllers/repairs_controller.rb`](@root/app/controllers/repairs_controller~2erb.md) · [`app/views/repairs/new.html.erb`](../../../app/views/repairs/new.html.erb)
- Page `repairs/show.html.erb` · [Ruby file `app/controllers/repairs_controller.rb`](@root/app/controllers/repairs_controller~2erb.md) · [`app/views/repairs/show.html.erb`](../../../app/views/repairs/show.html.erb)
- Page `sessions/new.html.erb` · [Ruby file `app/controllers/sessions_controller.rb`](@root/app/controllers/sessions_controller~2erb.md) · [`app/views/sessions/new.html.erb`](../../../app/views/sessions/new.html.erb)

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `pg`, and 1 relation of a part inside · [`Gemfile:7`](../../../Gemfile#L7)
- [e-mail server `SMTP`](../outside-service/service-smtp.md) · exact · 1 relation of a part inside · [`app/mailers/application_mailer.rb:2`](../../../app/mailers/application_mailer.rb#L2)
- [payment service `Stripe`](../outside-service/service-stripe.md) · exact · package `stripe`, and 2 relations of parts inside · [`Gemfile:14`](../../../Gemfile#L14)

## Used by

- [recurring task `collection_reminder`](../job/recurring-task-collection_reminder.md) · exact · 1 relation of a part inside · [`config/recurring.yml:2`](../../../config/recurring.yml#L2)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  job__recurring_task_collection_Ureminder>"recurring task collection_reminder"]
  ruby_app___Aroot("Rails app . · website"):::this
  outside_service__service_smtp[/"e-mail server SMTP"/]
  outside_service__service_stripe[/"payment service Stripe"/]
  job__recurring_task_collection_Ureminder --> ruby_app___Aroot
  ruby_app___Aroot --> data_store__database_postgresql
  ruby_app___Aroot --> outside_service__service_smtp
  ruby_app___Aroot --> outside_service__service_stripe
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 4 related parts outside and 7 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  job__recurring_task_collection_Ureminder>"recurring task collection_reminder"]:::outside
  outside_service__service_smtp[/"e-mail server SMTP"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph ruby_app___Aroot ["Rails app . · website"]
    ruby_app___Aroot__config["settings config"]
    ruby_app___Aroot__app["folder app"]
    ruby_app___Aroot__public["static folder public"]
  end
  ruby_app___Aroot__config --> ruby_app___Aroot__app
  ruby_app___Aroot__config --> outside_service__service_stripe
  job__recurring_task_collection_Ureminder --> ruby_app___Aroot__app
  ruby_app___Aroot__app --> data_store__database_postgresql
  ruby_app___Aroot__app --> outside_service__service_smtp
  ruby_app___Aroot__app --> outside_service__service_stripe
  ruby_app___Aroot__app --> ruby_app___Aroot__public
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `8 .rb, 2 .yml`. · uses 2, used by 0

### Row 2

- [folder `app`](@root/app.md) · No description yet. · uses 4, used by 2
- [static folder `public`](@root/public.md) · Static folder: files `2 .html, 1 .svg`. · uses 0, used by 1
