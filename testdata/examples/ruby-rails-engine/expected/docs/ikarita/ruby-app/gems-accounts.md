---
type: Part
title: "Rails engine gems/accounts"
description: "Sign-in by a magic link for Rails apps."
x-ikarita-format: "1"
---

[Map](../README.md) › Rails engine `gems/accounts`

# Rails engine `gems/accounts`

- Kind: Rails engine
- Output: library
- Code: [`gems/accounts/accounts.gemspec`](../../../gems/accounts/accounts.gemspec)
- Tags: `rails`

## What it does

The `description` in `accounts.gemspec`: Sign-in by a magic link for Rails apps.

The doc comment:

> Sign-in by a magic link.

Not on the map: 1 generated file.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails app `app-host`](app~2dhost.md) · exact · package dependency, and 1 relation of a part inside · [`app-host/Gemfile:4`](../../../app-host/Gemfile#L4)

## Neighbours

```mermaid
flowchart TB
  ruby_app__app_T2dhost("Rails app app-host · website")
  ruby_app__gems_accounts("Rails engine gems/accounts · library"):::this
  ruby_app__app_T2dhost --> ruby_app__gems_accounts
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app__app_T2dhost("Rails app app-host · website"):::outside
  subgraph ruby_app__gems_accounts ["Rails engine gems/accounts · library"]
    ruby_app__gems_accounts__app["folder app"]
    ruby_app__gems_accounts__lib["folder lib"]
  end
  ruby_app__app_T2dhost -.-> ruby_app__gems_accounts__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `gems/accounts/app`](gems-accounts/app.md) · No description in the code. · uses 0, used by 1
- [folder `gems/accounts/lib`](gems-accounts/lib.md) · No description in the code. · uses 0, used by 0
