---
type: Part
title: "folder app/services"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › folder `app/services`

# folder `app/services`

- Kind: folder
- Code: [`app/services/admin/a.rb`](../../../../../app/services/admin/a.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Rails models `app/models`](models.md) · approximate · 2 relations of parts inside · [`app/services/billing/compact.rb:3`](../../../../../app/services/billing/compact.rb#L3)
- [payment service `Stripe`](../../../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`app/services/billing/refund.rb:8`](../../../../../app/services/billing/refund.rb#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models["Rails models models"]
  ruby_app___Aroot__app__services["folder services"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  ruby_app___Aroot__app__services -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__services --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 5 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph ruby_app___Aroot__app__services ["folder services"]
    ruby_app___Aroot__app__services__fetcher_T2erb["Ruby file fetcher.rb"]
    ruby_app___Aroot__app__services__http_Uclient_T2erb["Ruby file http_client.rb"]
    ruby_app___Aroot__app__services__uses_Uadmin_T2erb["Ruby file uses_admin.rb"]
    ruby_app___Aroot__app__services__admin["folder admin"]
    ruby_app___Aroot__app__services__billing["folder billing"]
  end
  ruby_app___Aroot__app__services__fetcher_T2erb -.-> ruby_app___Aroot__app__services__http_Uclient_T2erb
  ruby_app___Aroot__app__services__uses_Uadmin_T2erb -.-> ruby_app___Aroot__app__services__admin
  ruby_app___Aroot__app__services__billing -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__services__billing --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/services/fetcher.rb`](services/fetcher~2erb.md) · No description in the code. · uses 1, used by 0
- [Ruby file `app/services/uses_admin.rb`](services/uses_admin~2erb.md) · No description in the code. · uses 1, used by 0
- [folder `app/services/billing`](services/billing.md) · No description in the code. · uses 2, used by 0

### Row 2

- [Ruby file `app/services/http_client.rb`](services/http_client~2erb.md) · No description in the code. · uses 0, used by 1
- [folder `app/services/admin`](services/admin.md) · No description in the code. · uses 0, used by 1
