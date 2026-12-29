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

- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- constants that Ruby finds through an ancestor or by a name in a string
- database packages that do not name their engine
  - [`app/models/application_record.rb:1`](../../app/models/application_record.rb#L1)
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the path of a request through the code
- the tables of a Rails app with no db/schema.rb and no db/structure.sql
  - [`config/application.rb`](../../config/application.rb)
- the tables of a database, and the code that reads or writes them
- the way in of this app: no pattern of this tool knows its routes
  - [`config/application.rb`](../../config/application.rb)

## Descriptions

13 of 17 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [JavaScript file `app/javascript/controllers/editor_controller.js`](ruby-app/@root/app/javascript/controllers/editor_controller~2ejs.md) · [`app/javascript/controllers/editor_controller.js`](../../app/javascript/controllers/editor_controller.js)
- [browser code `app/javascript`](ruby-app/@root/app/javascript.md) · [`app/javascript/application.js`](../../app/javascript/application.js)
- [folder `app/javascript/controllers`](ruby-app/@root/app/javascript/controllers.md) · [`app/javascript/controllers/editor_controller.js`](../../app/javascript/controllers/editor_controller.js)
- [Ruby file `app/channels/application_cable/channel.rb`](ruby-app/@root/app/channels/application_cable/channel~2erb.md) · [`app/channels/application_cable/channel.rb`](../../app/channels/application_cable/channel.rb)
- [Ruby file `app/channels/application_cable/connection.rb`](ruby-app/@root/app/channels/application_cable/connection~2erb.md) · [`app/channels/application_cable/connection.rb`](../../app/channels/application_cable/connection.rb)
- [Ruby file `app/controllers/application_controller.rb`](ruby-app/@root/app/controllers/application_controller~2erb.md) · [`app/controllers/application_controller.rb`](../../app/controllers/application_controller.rb)
- [Ruby file `app/controllers/notes_controller.rb`](ruby-app/@root/app/controllers/notes_controller~2erb.md) · [`app/controllers/notes_controller.rb`](../../app/controllers/notes_controller.rb)
- [Ruby file `app/models/application_record.rb`](ruby-app/@root/app/models/application_record~2erb.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [folder `app`](ruby-app/@root/app.md) · [`app/channels/application_cable/channel.rb`](../../app/channels/application_cable/channel.rb)
- [Rails channels `app/channels`](ruby-app/@root/app/channels.md) · [`app/channels/application_cable/channel.rb`](../../app/channels/application_cable/channel.rb)
- [folder `app/channels/application_cable`](ruby-app/@root/app/channels/application_cable.md) · [`app/channels/application_cable/channel.rb`](../../app/channels/application_cable/channel.rb)
- [Rails controllers `app/controllers`](ruby-app/@root/app/controllers.md) · [`app/controllers/application_controller.rb`](../../app/controllers/application_controller.rb)
- [Rails models `app/models`](ruby-app/@root/app/models.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Rails app `.`](ruby-app/@root.md) · website · Short notes that a team shares. · uses 0, used by 0
