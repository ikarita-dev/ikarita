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
- database packages that do not name their engine
  - [`app/models/application_record.rb:1`](../../app/models/application_record.rb#L1)
- entry points of frameworks with no pattern
- imports of a name that no package.json declares
  - [`app/javascript/application.js:2`](../../app/javascript/application.js#L2)
- outside services and databases that no package of the catalog names
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write

## Descriptions

10 of 15 parts have no description in the code.

The description of a part is its doc comment in the code.

- [JavaScript file `app/javascript/controllers/map_controller.js`](ruby-app/@root/app/javascript/controllers/map_controller~2ejs.md) · [`app/javascript/controllers/map_controller.js`](../../app/javascript/controllers/map_controller.js)
- [folder `agent`](js-app/@root/agent.md) · [`agent/server.js`](../../agent/server.js)
- [browser code `app/javascript`](ruby-app/@root/app/javascript.md) · [`app/javascript/application.js`](../../app/javascript/application.js)
- [folder `app/javascript/controllers`](ruby-app/@root/app/javascript/controllers.md) · [`app/javascript/controllers/map_controller.js`](../../app/javascript/controllers/map_controller.js)
- [Ruby file `app/controllers/application_controller.rb`](ruby-app/@root/app/controllers/application_controller~2erb.md) · [`app/controllers/application_controller.rb`](../../app/controllers/application_controller.rb)
- [Ruby file `app/controllers/trips_controller.rb`](ruby-app/@root/app/controllers/trips_controller~2erb.md) · [`app/controllers/trips_controller.rb`](../../app/controllers/trips_controller.rb)
- [Ruby file `app/models/application_record.rb`](ruby-app/@root/app/models/application_record~2erb.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [folder `app`](ruby-app/@root/app.md) · [`app/controllers/application_controller.rb`](../../app/controllers/application_controller.rb)
- [Rails controllers `app/controllers`](ruby-app/@root/app/controllers.md) · [`app/controllers/application_controller.rb`](../../app/controllers/application_controller.rb)
- [Rails models `app/models`](ruby-app/@root/app/models.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)

## The top of the repository

The top of the repository has 3 parts and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot("Node.js program trip-planner-agent")
  ruby_app___Aroot("Rails app . · website")
  outside_service__service_openai[/"AI service OpenAI"/]
  js_app___Aroot --> outside_service__service_openai
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [Node.js program `trip-planner-agent`](js-app/@root.md) · The planning assistant that runs beside the Rails app. · uses 1, used by 0
- [Rails app `.`](ruby-app/@root.md) · website · The trip planner: maps, stops and plans of a trip. · uses 0, used by 0

### Row 2

- [AI service `OpenAI`](outside-service/service-openai.md) · AI service. · uses 0, used by 1
