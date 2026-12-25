---
type: Part
title: "e-mail server SMTP"
description: "E-mail server."
x-ikarita-format: "1"
---

[Map](../README.md) › e-mail server `SMTP`

# e-mail server `SMTP`

- Kind: e-mail server
- Role: outside service
- Code: [`app/mailers/application_mailer.rb:2`](../../../app/mailers/application_mailer.rb#L2)

## Used for

`. › app › mailers ›`

- [Ruby file `app/mailers/application_mailer.rb`](../ruby-app/@root/app/mailers/application_mailer~2erb.md): The sender and the layout of each e-mail. Package `actionmailer`.

## What it does

- Package: `actionmailer in Gemfile`
- engine set in: [`config/environments/production.rb:5`](../../../config/environments/production.rb#L5)
- Variable with its name: `SMTP_ADDRESS`
- Variable with its name: `SMTP_PASSWORD`
- Variable with its name: `SMTP_USERNAME`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `.`](../ruby-app/@root.md) · exact · 1 relation of a part inside · [`app/mailers/application_mailer.rb:2`](../../../app/mailers/application_mailer.rb#L2)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  outside_service__service_smtp[/"e-mail server SMTP"/]:::this
  ruby_app___Aroot --> outside_service__service_smtp
  classDef this stroke-width:3px
```
