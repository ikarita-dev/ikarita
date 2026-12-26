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

28 of 29 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Rails app `.`](ruby-app/@root.md) · [`config/application.rb`](../../config/application.rb)
- [Rails app `other`](ruby-app/other.md) · [`other/config/application.rb`](../../other/config/application.rb)
- [Ruby file `app/models/both.rb`](ruby-app/@root/app/models/both~2erb.md) · [`app/models/both.rb`](../../app/models/both.rb)
- [Ruby file `app/models/child.rb`](ruby-app/@root/app/models/child~2erb.md) · [`app/models/child.rb`](../../app/models/child.rb)
- [Ruby file `app/models/foo_bar.rb`](ruby-app/@root/app/models/foo_bar~2erb.md) · [`app/models/foo_bar.rb`](../../app/models/foo_bar.rb)
- [Ruby file `app/models/foobar.rb`](ruby-app/@root/app/models/foobar~2erb.md) · [`app/models/foobar.rb`](../../app/models/foobar.rb)
- [Ruby file `app/models/order.rb`](ruby-app/@root/app/models/order~2erb.md) · [`app/models/order.rb`](../../app/models/order.rb)
- [Ruby file `app/models/user.rb`](ruby-app/@root/app/models/user~2erb.md) · [`app/models/user.rb`](../../app/models/user.rb)
- [Ruby file `app/services/admin/a.rb`](ruby-app/@root/app/services/admin/a~2erb.md) · [`app/services/admin/a.rb`](../../app/services/admin/a.rb)
- [Ruby file `app/services/admin/b.rb`](ruby-app/@root/app/services/admin/b~2erb.md) · [`app/services/admin/b.rb`](../../app/services/admin/b.rb)
- [Ruby file `app/services/admin/c.rb`](ruby-app/@root/app/services/admin/c~2erb.md) · [`app/services/admin/c.rb`](../../app/services/admin/c.rb)
- [Ruby file `app/services/billing/caller.rb`](ruby-app/@root/app/services/billing/caller~2erb.md) · [`app/services/billing/caller.rb`](../../app/services/billing/caller.rb)
- [Ruby file `app/services/billing/compact.rb`](ruby-app/@root/app/services/billing/compact~2erb.md) · [`app/services/billing/compact.rb`](../../app/services/billing/compact.rb)
- [Ruby file `app/services/billing/order.rb`](ruby-app/@root/app/services/billing/order~2erb.md) · [`app/services/billing/order.rb`](../../app/services/billing/order.rb)
- [Ruby file `app/services/billing/refund.rb`](ruby-app/@root/app/services/billing/refund~2erb.md) · [`app/services/billing/refund.rb`](../../app/services/billing/refund.rb)
- [Ruby file `app/services/fetcher.rb`](ruby-app/@root/app/services/fetcher~2erb.md) · [`app/services/fetcher.rb`](../../app/services/fetcher.rb)
- [Ruby file `app/services/http_client.rb`](ruby-app/@root/app/services/http_client~2erb.md) · [`app/services/http_client.rb`](../../app/services/http_client.rb)
- [Ruby file `app/services/uses_admin.rb`](ruby-app/@root/app/services/uses_admin~2erb.md) · [`app/services/uses_admin.rb`](../../app/services/uses_admin.rb)
- [Ruby file `other/app/models/account.rb`](ruby-app/other/app/models/account~2erb.md) · [`other/app/models/account.rb`](../../other/app/models/account.rb)
- [Ruby file `other/app/models/user.rb`](ruby-app/other/app/models/user~2erb.md) · [`other/app/models/user.rb`](../../other/app/models/user.rb)
- [folder `app`](ruby-app/@root/app.md) · [`app/helpers/application_helper.rb`](../../app/helpers/application_helper.rb)
- [view helpers `app/helpers`](ruby-app/@root/app/helpers.md) · [`app/helpers/application_helper.rb`](../../app/helpers/application_helper.rb)
- [Rails models `app/models`](ruby-app/@root/app/models.md) · [`app/models/both.rb`](../../app/models/both.rb)
- [folder `app/services`](ruby-app/@root/app/services.md) · [`app/services/admin/a.rb`](../../app/services/admin/a.rb)
- [folder `app/services/admin`](ruby-app/@root/app/services/admin.md) · [`app/services/admin/a.rb`](../../app/services/admin/a.rb)
- [folder `app/services/billing`](ruby-app/@root/app/services/billing.md) · [`app/services/billing/caller.rb`](../../app/services/billing/caller.rb)
- [folder `other/app`](ruby-app/other/app.md) · [`other/app/models/account.rb`](../../other/app/models/account.rb)
- [Rails models `other/app/models`](ruby-app/other/app/models.md) · [`other/app/models/account.rb`](../../other/app/models/account.rb)

## The top of the repository

The top of the repository has 3 parts and 1 relation.

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  ruby_app__other("Rails app other · website")
  outside_service__service_stripe[/"payment service Stripe"/]
  ruby_app___Aroot --> outside_service__service_stripe
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [Rails app `.`](ruby-app/@root.md) · website · No description yet. · uses 1, used by 0
- [Rails app `other`](ruby-app/other.md) · website · No description yet. · uses 0, used by 0

### Row 2

- [payment service `Stripe`](outside-service/service-stripe.md) · Payment service. · uses 0, used by 1
