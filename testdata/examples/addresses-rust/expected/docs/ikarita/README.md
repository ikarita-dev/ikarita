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

- Rust code inside macro calls
- Rust relations through a re-export, a glob import or a method call
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls through a trait
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- static folders of Rust code in a library other than tower-http, Actix, Rocket, Warp, rust-embed and include_dir
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux
- which Rust code a cfg condition or a feature turns off
- worker::Router routes that are not in one chain from Router::new

## Descriptions

7 of 8 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [module `reach::age`](crate/reach/age.md) · [`src/age.rs`](../../src/age.rs)
- [module `reach::ai`](crate/reach/ai.md) · [`src/ai.rs`](../../src/ai.rs)
- [module `reach::card`](crate/reach/card.md) · [`src/card.rs`](../../src/card.rs)
- [module `reach::edge`](crate/reach/edge.md) · [`src/edge.rs`](../../src/edge.rs)
- [module `reach::mail`](crate/reach/mail.md) · [`src/mail.rs`](../../src/mail.rs)
- [module `reach::space`](crate/reach/space.md) · [`src/space.rs`](../../src/space.rs)
- [module `reach::zip`](crate/reach/zip.md) · [`src/zip.rs`](../../src/zip.rs)

## The top of the repository

The top of the repository has 8 parts and 7 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [crate `reach`](crate/reach.md) · binary · A program that reaches services over the network. · uses 7, used by 0

### Row 2

- [AI service `OpenAI`](outside-service/service-openai.md) · AI service. · uses 0, used by 1
- [chat service `Slack`](outside-service/service-slack.md) · Chat service. · uses 0, used by 1
- [chat service `Telegram`](outside-service/service-telegram.md) · Chat service. · uses 0, used by 1
- [email service `ZeptoMail`](outside-service/service-zeptomail.md) · Email service. · uses 0, used by 1
- [web address `api.agify.io`](outside-service/web-address-agify.io.md) · Web address. · uses 0, used by 1
- [web address `api.nasa.gov`](outside-service/web-address-nasa.gov.md) · Web address. · uses 0, used by 1

### Row 3

- [web address `api.zippopotam.us`](outside-service/web-address-zippopotam.us.md) · Web address. · uses 0, used by 1
