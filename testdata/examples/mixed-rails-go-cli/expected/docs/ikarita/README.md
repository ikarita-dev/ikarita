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

- Go code that build constraints exclude for linux/amd64
- Go imports that a replace directive sends to a different module
- SQL tables
- UTCP entry points
- calls over the network with no fixed address or path in the code
- calls through a trait
- constants that Ruby finds through an ancestor or by a name in a string
- entry points of frameworks with no pattern
- net/http routes on a mux that the map does not know by its type or its constructor
- outside services and databases that no package of the catalog names
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write

## Descriptions

5 of 11 parts have no description in the code.

The description of a part is its doc comment in the code.

- [Ruby file `app/models/application_record.rb`](ruby-app/@root/app/models/application_record~2erb.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [folder `app`](ruby-app/@root/app.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [Rails models `app/models`](ruby-app/@root/app/models.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [Rails concerns `app/models/concerns`](ruby-app/@root/app/models/concerns.md) · [`app/models/concerns/priceable.rb`](../../app/models/concerns/priceable.rb)
- [folder `lib`](ruby-app/@root/lib.md) · [`lib/tax_table.rb`](../../lib/tax_table.rb)

## The top of the repository

The top of the repository has 2 parts and 0 relations.

```mermaid
flowchart TB
  go_module__cli{{"Go module cli"}}
  ruby_app___Aroot("Rails app . · website")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Go module `cli`](go-module/cli.md) · Package main is the command line of the shop. · uses 0, used by 0
- [Rails app `.`](ruby-app/@root.md) · website · The shop: orders, payments and receipts for small sellers. · uses 0, used by 0
