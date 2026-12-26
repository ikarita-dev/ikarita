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

- Gemfiles and gemspecs that cannot be read
  - [`Gemfile`](../../Gemfile)
- Ruby files that the map reads only in part
  - [`broken.rb`](../../broken.rb)
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- constants that Ruby finds through an ancestor or by a name in a string
- entry points of frameworks with no pattern
- files too large or too deeply nested to read
  - [`latin.rb`](../../latin.rb)
- gems that the Gemfile declares in code
  - [`extra/Gemfile:2`](../../extra/Gemfile#L2)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- requires of a file that the repository does not hold
  - [`app.rb:1`](../../app.rb#L1)
- requires whose path is not a fixed text
  - [`app.rb:2`](../../app.rb#L2)
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

6 of 7 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Sinatra app `.`](ruby-app/@root.md) · [`config.ru`](../../config.ru)
- [Ruby program `extra`](ruby-app/extra.md) · [`extra/Gemfile`](../../extra/Gemfile)
- [Ruby file `app.rb`](ruby-app/@root/app~2erb.md) · [`app.rb`](../../app.rb)
- [Ruby file `broken.rb`](ruby-app/@root/broken~2erb.md) · [`broken.rb`](../../broken.rb)
- [Ruby file `extra/main.rb`](ruby-app/extra/main~2erb.md) · [`extra/main.rb`](../../extra/main.rb)
- [Ruby file `latin.rb`](ruby-app/@root/latin~2erb.md) · [`latin.rb`](../../latin.rb)

## The top of the repository

The top of the repository has 2 parts and 0 relations.

```mermaid
flowchart TB
  ruby_app___Aroot("Sinatra app . · website")
  ruby_app__extra("Ruby program extra")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Sinatra app `.`](ruby-app/@root.md) · website · No description yet. · uses 0, used by 0
- [Ruby program `extra`](ruby-app/extra.md) · No description yet. · uses 0, used by 0
