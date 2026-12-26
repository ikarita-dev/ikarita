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

- The way in: [routes `config/routes.rb`](ruby-app/@root/config/routes~2erb.md) · URLs: 3
- The code that answers: [Rails controllers `app/controllers`](ruby-app/@root/app/controllers.md)
- The data: [Rails models `app/models`](ruby-app/@root/app/models.md)
- The pages: [templates `app/views`](ruby-app/@root/app/views.md)

In [Rails engine `gems/members`](ruby-app/gems-members.md):

- The way in: [routes `gems/members/config/routes.rb`](ruby-app/gems-members/config/routes~2erb.md) · URLs: 2
- The code that answers: [Rails controllers `gems/members/app/controllers`](ruby-app/gems-members/app/controllers.md)
- The pages: [templates `gems/members/app/views`](ruby-app/gems-members/app/views.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that can use its file: check them after a change of it. An address that uses it only through a gem, or through an object that the code does not name, is not in this list.

## What the map did not look for

- Go code that build constraints exclude for linux/amd64
- Go imports that a replace directive sends to a different module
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
- static folders of Go code in a library other than net/http, Gin, Echo and Fiber
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

14 of 22 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [website `site`](js-app/site.md) · [`site/package.json`](../../site/package.json)
- [JavaScript file `site/main.js`](js-app/site/main~2ejs.md) · [`site/main.js`](../../site/main.js)
- [Rails app `.`](ruby-app/@root.md) · [`config/application.rb`](../../config/application.rb)
- [Ruby file `app/controllers/application_controller.rb`](ruby-app/@root/app/controllers/application_controller~2erb.md) · [`app/controllers/application_controller.rb`](../../app/controllers/application_controller.rb)
- [Ruby file `app/models/application_record.rb`](ruby-app/@root/app/models/application_record~2erb.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [Ruby file `gems/members/lib/members.rb`](ruby-app/gems-members/lib/members~2erb.md) · [`gems/members/lib/members.rb`](../../gems/members/lib/members.rb)
- [folder `app`](ruby-app/@root/app.md) · [`app/controllers/application_controller.rb`](../../app/controllers/application_controller.rb)
- [Rails controllers `app/controllers`](ruby-app/@root/app/controllers.md) · [`app/controllers/application_controller.rb`](../../app/controllers/application_controller.rb)
- [Rails models `app/models`](ruby-app/@root/app/models.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [folder `gems/members/app`](ruby-app/gems-members/app.md) · [`gems/members/app/controllers/members/voices_controller.rb`](../../gems/members/app/controllers/members/voices_controller.rb)
- [Rails controllers `gems/members/app/controllers`](ruby-app/gems-members/app/controllers.md) · [`gems/members/app/controllers/members/voices_controller.rb`](../../gems/members/app/controllers/members/voices_controller.rb)
- [folder `gems/members/app/controllers/members`](ruby-app/gems-members/app/controllers/members.md) · [`gems/members/app/controllers/members/voices_controller.rb`](../../gems/members/app/controllers/members/voices_controller.rb)
- [folder `gems/members/lib`](ruby-app/gems-members/lib.md) · [`gems/members/lib/members.rb`](../../gems/members/lib/members.rb)
- [folder `gems/members/lib/members`](ruby-app/gems-members/lib/members.md) · [`gems/members/lib/members/engine.rb`](../../gems/members/lib/members/engine.rb)

## The top of the repository

The top of the repository has 5 parts and 2 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  go_module__cli{{"Go module cli"}}
  js_app__site("website site")
  ruby_app___Aroot("Rails app . · website")
  ruby_app__gems_members("Rails engine gems/members · library")
  ruby_app___Aroot --> data_store__database_postgresql
  ruby_app___Aroot --> ruby_app__gems_members
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Go module `cli`](go-module/cli.md) · Command cli prints the next concert. · uses 0, used by 0
- [website `site`](js-app/site.md) · No description yet. · uses 0, used by 0
- [Rails app `.`](ruby-app/@root.md) · website · No description yet. · uses 2, used by 0

### Row 2

- [Rails engine `gems/members`](ruby-app/gems-members.md) · library · The pages of the members · uses 0, used by 1

### Row 3

- [PostgreSQL database `PostgreSQL`](data-store/database-postgresql.md) · PostgreSQL database. · uses 0, used by 1
