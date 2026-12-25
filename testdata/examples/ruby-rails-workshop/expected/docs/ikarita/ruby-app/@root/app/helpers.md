---
type: Part
title: "view helpers app/helpers"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › view helpers `app/helpers`

# view helpers `app/helpers`

- Kind: view helpers
- Code: [`app/helpers/application_helper.rb`](../../../../../app/helpers/application_helper.rb)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails mailers `app/mailers`](mailers.md) · approximate · 1 relation of a part inside · [`app/mailers/application_mailer.rb:3`](../../../../../app/mailers/application_mailer.rb#L3)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__helpers["view helpers helpers"]:::this
  ruby_app___Aroot__app__mailers["Rails mailers mailers"]
  ruby_app___Aroot__app__mailers -.-> ruby_app___Aroot__app__helpers
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app___Aroot__app__mailers["Rails mailers mailers"]:::outside
  subgraph ruby_app___Aroot__app__helpers ["view helpers helpers"]
    ruby_app___Aroot__app__helpers__application_Uhelper_T2erb["Ruby file application_helper.rb"]
  end
  ruby_app___Aroot__app__mailers -.-> ruby_app___Aroot__app__helpers__application_Uhelper_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/helpers/application_helper.rb`](helpers/application_helper~2erb.md) · Writes amounts of money and dates for the pages. · uses 0, used by 1
