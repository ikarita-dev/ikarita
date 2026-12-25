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
- calls through a trait
- constants that Ruby finds through an ancestor or by a name in a string
- database packages that do not name their engine
  - [`app/models/application_record.rb:1`](../../app/models/application_record.rb#L1)
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

12 of 18 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [website `cli-site`](js-app/cli~2dsite.md) · [`cli-site/index.html`](../../cli-site/index.html)
- [JavaScript file `app/views/pwa/service-worker.js`](ruby-app/@root/app/views/pwa/service~2dworker~2ejs.md) · [`app/views/pwa/service-worker.js`](../../app/views/pwa/service-worker.js)
- [JavaScript file `cli-site/app.js`](js-app/cli~2dsite/app~2ejs.md) · [`cli-site/app.js`](../../cli-site/app.js)
- [browser code `app/javascript`](ruby-app/@root/app/javascript.md) · [`app/javascript/application.js`](../../app/javascript/application.js)
- [folder `app/javascript/controllers`](ruby-app/@root/app/javascript/controllers.md) · [`app/javascript/controllers/phone_controller.js`](../../app/javascript/controllers/phone_controller.js)
- [Rails views `app/views`](ruby-app/@root/app/views.md) · [`app/views/pwa/service-worker.js`](../../app/views/pwa/service-worker.js)
- [folder `app/views/pwa`](ruby-app/@root/app/views/pwa.md) · [`app/views/pwa/service-worker.js`](../../app/views/pwa/service-worker.js)
- [Ruby file `app/controllers/application_controller.rb`](ruby-app/@root/app/controllers/application_controller~2erb.md) · [`app/controllers/application_controller.rb`](../../app/controllers/application_controller.rb)
- [Ruby file `app/models/application_record.rb`](ruby-app/@root/app/models/application_record~2erb.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [folder `app`](ruby-app/@root/app.md) · [`app/controllers/application_controller.rb`](../../app/controllers/application_controller.rb)
- [Rails controllers `app/controllers`](ruby-app/@root/app/controllers.md) · [`app/controllers/application_controller.rb`](../../app/controllers/application_controller.rb)
- [Rails models `app/models`](ruby-app/@root/app/models.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)

## The top of the repository

The top of the repository has 4 parts and 2 relations.

```mermaid
flowchart TB
  js_app__cli_T2dsite("website cli-site")
  ruby_app___Aroot("Rails app . · website")
  outside_service__service_anthropic[/"AI service Anthropic"/]
  outside_service__service_twilio[/"SMS service Twilio"/]
  ruby_app___Aroot --> outside_service__service_anthropic
  ruby_app___Aroot --> outside_service__service_twilio
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [website `cli-site`](js-app/cli~2dsite.md) · No description yet. · uses 0, used by 0
- [Rails app `.`](ruby-app/@root.md) · website · The phone desk: calls between the support team and the customers. · uses 2, used by 0

### Row 2

- [AI service `Anthropic`](outside-service/service-anthropic.md) · AI service. · uses 0, used by 1
- [SMS service `Twilio`](outside-service/service-twilio.md) · SMS service. · uses 0, used by 1
