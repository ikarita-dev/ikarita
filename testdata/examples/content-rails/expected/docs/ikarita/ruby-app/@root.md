---
type: Part
title: "Rails app ."
description: "The help desk of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › Rails app `.`

# Rails app `.`

- Kind: Rails app
- Output: website
- Code: [`config/application.rb`](../../../config/application.rb)
- Tags: `rails`
- Module: `Help`

## What it does

> The help desk of the shop.

## Entry points and pages

- REST `GET /faqs` · [Ruby file `app/controllers/faqs_controller.rb`](@root/app/controllers/faqs_controller~2erb.md) · [`app/controllers/faqs_controller.rb:3`](../../../app/controllers/faqs_controller.rb#L3)

## Uses

- [content folder `content`](../data-store/content-folder-content.md) · approximate · reads `content`, 1 relation of a part inside · [`app/models/faq.rb:6`](../../../app/models/faq.rb#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]
  ruby_app___Aroot("Rails app . · website"):::this
  ruby_app___Aroot -.-> data_store__content_folder_content
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  subgraph ruby_app___Aroot ["Rails app . · website"]
    ruby_app___Aroot__config["settings config"]
    ruby_app___Aroot__app["folder app"]
    ruby_app___Aroot__public["static folder public"]
  end
  ruby_app___Aroot__config --> ruby_app___Aroot__app
  ruby_app___Aroot__app -.-> data_store__content_folder_content
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `1 .rb, 1 .yml`. · uses 1, used by 0
- [static folder `public`](@root/public.md) · Static folder: files `1 .html, 1 .ico`. · uses 0, used by 0

### Row 2

- [folder `app`](@root/app.md) · No description yet. · uses 1, used by 1
