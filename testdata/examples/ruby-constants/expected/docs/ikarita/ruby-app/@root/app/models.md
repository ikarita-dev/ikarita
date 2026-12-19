---
type: Part
title: "Rails models app/models"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › Rails models `app/models`

# Rails models `app/models`

- Kind: Rails models
- Code: [`app/models/both.rb`](../../../../../app/models/both.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `app/services`](services.md) · approximate · 2 relations of parts inside · [`app/services/billing/compact.rb:3`](../../../../../app/services/billing/compact.rb#L3)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models["Rails models models"]:::this
  ruby_app___Aroot__app__services["folder services"]
  ruby_app___Aroot__app__services -.-> ruby_app___Aroot__app__models
  classDef this stroke-width:3px
```

## Inside

This part has 6 parts inside, 1 related part outside and 4 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__services["folder services"]:::outside
  subgraph ruby_app___Aroot__app__models ["Rails models models"]
    ruby_app___Aroot__app__models__both_T2erb["Ruby file both.rb"]
    ruby_app___Aroot__app__models__child_T2erb["Ruby file child.rb"]
    ruby_app___Aroot__app__models__foo_Ubar_T2erb["Ruby file foo_bar.rb"]
    ruby_app___Aroot__app__models__foobar_T2erb["Ruby file foobar.rb"]
    ruby_app___Aroot__app__models__order_T2erb["Ruby file order.rb"]
    ruby_app___Aroot__app__models__user_T2erb["Ruby file user.rb"]
  end
  ruby_app___Aroot__app__models__both_T2erb -.-> ruby_app___Aroot__app__models__foo_Ubar_T2erb
  ruby_app___Aroot__app__models__both_T2erb -.-> ruby_app___Aroot__app__models__foobar_T2erb
  ruby_app___Aroot__app__models__child_T2erb -.-> ruby_app___Aroot__app__models__order_T2erb
  ruby_app___Aroot__app__services -.-> ruby_app___Aroot__app__models__order_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/models/both.rb`](models/both~2erb.md) · No description in the code. · uses 2, used by 0
- [Ruby file `app/models/child.rb`](models/child~2erb.md) · No description in the code. · uses 1, used by 0
- [Ruby file `app/models/user.rb`](models/user~2erb.md) · No description in the code. · uses 0, used by 0

### Row 2

- [Ruby file `app/models/foo_bar.rb`](models/foo_bar~2erb.md) · No description in the code. · uses 0, used by 1
- [Ruby file `app/models/foobar.rb`](models/foobar~2erb.md) · No description in the code. · uses 0, used by 1
- [Ruby file `app/models/order.rb`](models/order~2erb.md) · No description in the code. · uses 0, used by 2
