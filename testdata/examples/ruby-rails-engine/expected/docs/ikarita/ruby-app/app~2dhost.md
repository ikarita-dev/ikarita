---
type: Part
title: "Rails app app-host"
description: "The host app of the accounts."
x-ikarita-format: "1"
---

[Map](../README.md) › Rails app `app-host`

# Rails app `app-host`

- Kind: Rails app
- Output: website
- Code: [`app-host/config/application.rb`](../../../app-host/config/application.rb)
- Tags: `rails`
- Module: `Host`

## What it does

> The host app of the accounts.

## Entry points and pages

None.

## Uses

- [Rails engine `gems/accounts`](gems-accounts.md) · exact · package dependency, and 1 relation of a part inside · [`app-host/Gemfile:4`](../../../app-host/Gemfile#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app__app_T2dhost("Rails app app-host · website"):::this
  ruby_app__gems_accounts("Rails engine gems/accounts · library")
  ruby_app__app_T2dhost --> ruby_app__gems_accounts
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app__gems_accounts("Rails engine gems/accounts · library"):::outside
  subgraph ruby_app__app_T2dhost ["Rails app app-host · website"]
    ruby_app__app_T2dhost__config["settings config"]
    ruby_app__app_T2dhost__app["folder app"]
  end
  ruby_app__app_T2dhost__app -.-> ruby_app__gems_accounts
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `app-host/config`](app~2dhost/config.md) · Settings: files `1 .rb`. · uses 0, used by 0
- [folder `app-host/app`](app~2dhost/app.md) · No description yet. · uses 1, used by 0
