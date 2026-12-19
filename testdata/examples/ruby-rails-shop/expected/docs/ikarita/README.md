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
- calls over the network with no fixed address or path in the code
- calls through a trait
- constants that Ruby finds through an ancestor or by a name in a string
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write

## Descriptions

15 of 24 parts have no description in the code.

The description of a part is its doc comment in the code.

- [Node.js program `app`](js-app/@root.md) · [`package.json`](../../package.json)
- [folder `app`](js-app/@root/app.md) · [`app/javascript/controllers/cart_controller.js`](../../app/javascript/controllers/cart_controller.js)
- [folder `app/javascript`](js-app/@root/app/javascript.md) · [`app/javascript/controllers/cart_controller.js`](../../app/javascript/controllers/cart_controller.js)
- [folder `app/javascript/controllers`](js-app/@root/app/javascript/controllers.md) · [`app/javascript/controllers/cart_controller.js`](../../app/javascript/controllers/cart_controller.js)
- [Ruby file `app/jobs/application_job.rb`](ruby-app/@root/app/jobs/application_job~2erb.md) · [`app/jobs/application_job.rb`](../../app/jobs/application_job.rb)
- [Ruby file `app/models/application_record.rb`](ruby-app/@root/app/models/application_record~2erb.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [Ruby file `app/models/customer.rb`](ruby-app/@root/app/models/customer~2erb.md) · [`app/models/customer.rb`](../../app/models/customer.rb)
- [folder `app`](ruby-app/@root/app.md) · [`app/controllers/application_controller.rb`](../../app/controllers/application_controller.rb)
- [folder `app/controllers`](ruby-app/@root/app/controllers.md) · [`app/controllers/application_controller.rb`](../../app/controllers/application_controller.rb)
- [folder `app/jobs`](ruby-app/@root/app/jobs.md) · [`app/jobs/application_job.rb`](../../app/jobs/application_job.rb)
- [folder `app/models`](ruby-app/@root/app/models.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [folder `app/models/concerns`](ruby-app/@root/app/models/concerns.md) · [`app/models/concerns/priceable.rb`](../../app/models/concerns/priceable.rb)
- [folder `app/services`](ruby-app/@root/app/services.md) · [`app/services/billing/refund.rb`](../../app/services/billing/refund.rb)
- [folder `app/services/billing`](ruby-app/@root/app/services/billing.md) · [`app/services/billing/refund.rb`](../../app/services/billing/refund.rb)
- [folder `lib`](ruby-app/@root/lib.md) · [`lib/tax_table.rb`](../../lib/tax_table.rb)

## The top of the repository

The top of the repository has 2 parts and 0 relations.

```mermaid
flowchart TB
  js_app___Aroot("Node.js program app")
  ruby_app___Aroot("Rails app shop · website")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Node.js program `app`](js-app/@root.md) · No description in the code. · uses 0, used by 0
- [Rails app `shop`](ruby-app/@root.md) · website · The shop: orders, payments and receipts for small sellers. · uses 0, used by 0
