---
type: Part
title: "Vite website web"
description: "The shop website."
x-ikarita-format: "1"
---

[Map](../README.md) › Vite website `web`

# Vite website `web`

- Kind: Vite website
- Code: [`web/package.json`](../../../web/package.json)
- Tags: `vite`

## What it does

The `description` in `package.json`: The shop website.

The doc comment:

> The start of the shop website.

Not on the map: 1 configuration file.

## Entry points and pages

- Page `index.html` · [`web/index.html`](../../../web/index.html)

## Uses

- [analytics service `PostHog`](../outside-service/service-posthog.md) · exact · 1 relation of a part inside · [`web/src/track.ts:2`](../../../web/src/track.ts#L2)
- [e-mail server `SMTP`](../outside-service/service-smtp.md) · exact · package `nodemailer`, and 1 relation of a part inside · [`web/package.json:8`](../../../web/package.json#L8)
- [payment service `Stripe`](../outside-service/service-stripe.md) · exact · package `@stripe/stripe-js`, package `stripe`, and 2 relations of parts inside · [`web/package.json:7`](../../../web/package.json#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__web("Vite website web"):::this
  outside_service__service_posthog[/"analytics service PostHog"/]
  outside_service__service_smtp[/"e-mail server SMTP"/]
  outside_service__service_stripe[/"payment service Stripe"/]
  js_app__web --> outside_service__service_posthog
  js_app__web --> outside_service__service_smtp
  js_app__web --> outside_service__service_stripe
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  outside_service__service_posthog[/"analytics service PostHog"/]:::outside
  outside_service__service_smtp[/"e-mail server SMTP"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph js_app__web ["Vite website web"]
    js_app__web__src["folder src"]
  end
  js_app__web__src --> outside_service__service_posthog
  js_app__web__src --> outside_service__service_smtp
  js_app__web__src --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `web/src`](web/src.md) · No description yet. · uses 3, used by 0
