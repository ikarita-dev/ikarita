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
- the way in of this app: no pattern of this tool knows its routes
  - [`app-host/config/application.rb`](../../app-host/config/application.rb)
  - [`gems/accounts/accounts.gemspec`](../../gems/accounts/accounts.gemspec)

## Descriptions

8 of 16 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [folder `app-host/app`](ruby-app/app~2dhost/app.md) · [`app-host/app/controllers/sessions_controller.rb`](../../app-host/app/controllers/sessions_controller.rb)
- [Rails controllers `app-host/app/controllers`](ruby-app/app~2dhost/app/controllers.md) · [`app-host/app/controllers/sessions_controller.rb`](../../app-host/app/controllers/sessions_controller.rb)
- [folder `gems/accounts/app`](ruby-app/gems-accounts/app.md) · [`gems/accounts/app/controllers/accounts/sessions_controller.rb`](../../gems/accounts/app/controllers/accounts/sessions_controller.rb)
- [Rails controllers `gems/accounts/app/controllers`](ruby-app/gems-accounts/app/controllers.md) · [`gems/accounts/app/controllers/accounts/sessions_controller.rb`](../../gems/accounts/app/controllers/accounts/sessions_controller.rb)
- [folder `gems/accounts/app/controllers/accounts`](ruby-app/gems-accounts/app/controllers/accounts.md) · [`gems/accounts/app/controllers/accounts/sessions_controller.rb`](../../gems/accounts/app/controllers/accounts/sessions_controller.rb)
- [folder `gems/accounts/app/services`](ruby-app/gems-accounts/app/services.md) · [`gems/accounts/app/services/accounts/magic_link.rb`](../../gems/accounts/app/services/accounts/magic_link.rb)
- [folder `gems/accounts/app/services/accounts`](ruby-app/gems-accounts/app/services/accounts.md) · [`gems/accounts/app/services/accounts/magic_link.rb`](../../gems/accounts/app/services/accounts/magic_link.rb)
- [folder `gems/accounts/lib`](ruby-app/gems-accounts/lib.md) · [`gems/accounts/lib/accounts.rb`](../../gems/accounts/lib/accounts.rb)

## The top of the repository

The top of the repository has 2 parts and 1 relation.

```mermaid
flowchart TB
  ruby_app__app_T2dhost("Rails app app-host · website")
  ruby_app__gems_accounts("Rails engine gems/accounts · library")
  ruby_app__app_T2dhost --> ruby_app__gems_accounts
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Rails app `app-host`](ruby-app/app~2dhost.md) · website · The host app of the accounts. · uses 1, used by 0

### Row 2

- [Rails engine `gems/accounts`](ruby-app/gems-accounts.md) · library · Sign-in by a magic link for Rails apps. · uses 0, used by 1
