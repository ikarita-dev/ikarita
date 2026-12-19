---
type: Part
title: "folder app/services/admin"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `shop`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/services`](../services.md) › folder `app/services/admin`

# folder `app/services/admin`

- Kind: folder
- Code: [`app/services/admin/a.rb`](../../../../../../app/services/admin/a.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Ruby file `app/services/uses_admin.rb`](uses_admin~2erb.md) · approximate · 1 relation of a part inside · [`app/services/uses_admin.rb:3`](../../../../../../app/services/uses_admin.rb#L3)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__services__uses_Uadmin_T2erb["Ruby file uses_admin.rb"]
  ruby_app___Aroot__app__services__admin["folder admin"]:::this
  ruby_app___Aroot__app__services__uses_Uadmin_T2erb -.-> ruby_app___Aroot__app__services__admin
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app___Aroot__app__services__uses_Uadmin_T2erb["Ruby file uses_admin.rb"]:::outside
  subgraph ruby_app___Aroot__app__services__admin ["folder admin"]
    ruby_app___Aroot__app__services__admin__a_T2erb["Ruby file a.rb"]
    ruby_app___Aroot__app__services__admin__b_T2erb["Ruby file b.rb"]
    ruby_app___Aroot__app__services__admin__c_T2erb["Ruby file c.rb"]
  end
  ruby_app___Aroot__app__services__uses_Uadmin_T2erb -.-> ruby_app___Aroot__app__services__admin__a_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/services/admin/a.rb`](admin/a~2erb.md) · No description in the code. · uses 0, used by 1
- [Ruby file `app/services/admin/b.rb`](admin/b~2erb.md) · No description in the code. · uses 0, used by 0
- [Ruby file `app/services/admin/c.rb`](admin/c~2erb.md) · No description in the code. · uses 0, used by 0
