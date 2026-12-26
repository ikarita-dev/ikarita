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

13 of 23 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Ruby file `app/models/divider.rb`](ruby-app/@root/app/models/divider~2erb.md) · [`app/models/divider.rb`](../../app/models/divider.rb)
- [Ruby file `app/models/gap.rb`](ruby-app/@root/app/models/gap~2erb.md) · [`app/models/gap.rb`](../../app/models/gap.rb)
- [Ruby file `app/models/nodoc.rb`](ruby-app/@root/app/models/nodoc~2erb.md) · [`app/models/nodoc.rb`](../../app/models/nodoc.rb)
- [Ruby file `app/models/rubocop.rb`](ruby-app/@root/app/models/rubocop~2erb.md) · [`app/models/rubocop.rb`](../../app/models/rubocop.rb)
- [Ruby file `app/services/billing/invoice.rb`](ruby-app/@root/app/services/billing/invoice~2erb.md) · [`app/services/billing/invoice.rb`](../../app/services/billing/invoice.rb)
- [Ruby file `gems/only-description/lib/only/description.rb`](ruby-app/gems-only~2ddescription/lib/only/description~2erb.md) · [`gems/only-description/lib/only/description.rb`](../../gems/only-description/lib/only/description.rb)
- [folder `app`](ruby-app/@root/app.md) · [`app/models/admin/compact.rb`](../../app/models/admin/compact.rb)
- [Rails models `app/models`](ruby-app/@root/app/models.md) · [`app/models/admin/compact.rb`](../../app/models/admin/compact.rb)
- [folder `app/models/admin`](ruby-app/@root/app/models/admin.md) · [`app/models/admin/compact.rb`](../../app/models/admin/compact.rb)
- [folder `app/services`](ruby-app/@root/app/services.md) · [`app/services/billing.rb`](../../app/services/billing.rb)
- [folder `gems/only-description/lib`](ruby-app/gems-only~2ddescription/lib.md) · [`gems/only-description/lib/only/description.rb`](../../gems/only-description/lib/only/description.rb)
- [folder `gems/only-description/lib/only`](ruby-app/gems-only~2ddescription/lib/only.md) · [`gems/only-description/lib/only/description.rb`](../../gems/only-description/lib/only/description.rb)
- [folder `lib`](ruby-app/@root/lib.md) · [`lib/script.rb`](../../lib/script.rb)

## The top of the repository

The top of the repository has 2 parts and 0 relations.

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  ruby_app__gems_only_T2ddescription("gem gems/only-description · library")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Rails app `.`](ruby-app/@root.md) · website · The notes of the staff. · uses 0, used by 0
- [gem `gems/only-description`](ruby-app/gems-only~2ddescription.md) · library · A gem with only a description. · uses 0, used by 0
