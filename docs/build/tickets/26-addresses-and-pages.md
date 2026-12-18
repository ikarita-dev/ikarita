---
type: Ticket
title: "Addresses, website calls and the pages of frameworks"
description: "Builds 0.1.0-alpha.8: the hosts of the catalog, the address facts of the Rust, Go and JavaScript readers with the request rule, the own hosts of the Wrangler routes, the web address parts, the pages and routes of Next.js, Astro and SvelteKit, the dashed line from a website to its API, the card and the committed pages; in nine slices that each pass all tests."
x-wayfinder-type: task
x-wayfinder-status: in-progress
x-wayfinder-blocked-by: ["25"]
x-ikarita-milestone: "0.1.0-alpha.8"
tags: [ikarita, build, alpha-8]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-18T13:08:52+09:00" }
---

## Question

Build the rest of D213 and D288 (D300 to D319): the outside services that
the code reaches by an address, a box `web address` for a host that no
catalog names when the code calls it, the dashed line from a website to
the part that serves the path that it calls, and the pages and routes of
Next.js, Astro and SvelteKit as items of their part. The map says openly
that an address in the code does not prove a call in production.

This is step 26 of [the build order](/spec/16c-build-order.md). The lead
reviews the spec before the build starts.

## Spec files

- [Outside services found by an address](/spec/22a-addresses.md) (`22a`)
- [The hosts of the catalog](/spec/22b-hosts.md) (`22b`)
- [The line from a website to its API, and the pages of frameworks](/spec/22c-website-api-pages.md) (`22c`)
- [The card, the pictures and the pages of addresses](/spec/22d-addresses-view.md) (`22d`)
- The sections of `02b`, `02c`, `02d`, `03a`, `03c`, `06a`, `09a`, `12e`,
  `12g`, `14a`, `21a` and `21c` that name `22a` to `22d`.

## Blocked by

- [Services, databases and jobs](/build/tickets/25-services-and-jobs.md):
  the catalog, the service parts, the card of 21d and format 3.

## The smallest good release

`0.1.0-alpha.8` is the addresses, the website calls and the pages
(D300). When the release grows too large, the lead moves slice 9 (the
Wrangler variables) first, then slice 5 (the pages and routes) with the
Vercel cron line, to `0.1.0-alpha.9`; the addresses and the website line
stay (small releases, D213).

## New example repositories

Made by the build worker, each with its `expected/` files (03b). The hosts
are public services or reserved names; no example names a private project.

| Example | What it holds | What it proves |
| --- | --- | --- |
| `addresses-js` | A Node program `app/` with `dependencies` `resend`. `src/mail.ts`: `import { Resend } from "resend"`, `const API = "https://api.resend.com"`, `fetch(`${API}/emails`)`, `process.env.RESEND_API_KEY`. `src/forecast.ts`: `` const url = `https://api.nasa.gov/planetary/apod?date=${day}`; await fetch(url) ``. `src/images.ts`: `fetch("https://images-api.nasa.gov/search?q=" + q)`. `src/repo.ts`: `` fetch(`https://api.github.com/repos/${r}`) ``. `src/links.ts`: `export const BOOKING = "https://cal.acme-booking.dev/meet"` with no call. `src/svg.ts`: `document.createElementNS("http://www.w3.org/2000/svg", "svg")`. `src/local.ts`: `fetch("http://localhost:8025/api")`, `fetch("http://10.0.0.5/x")`, `fetch("http://mailpit:8025")`. `src/notes.ts`: a comment with `https://api.typeform.com`, and `"see https://api.typeform.com"`. `src/Footer.tsx`: `<a href="https://status.acme.dev">` and `<Script src="https://challenges.cloudflare.com/x.js" />`. `src/dyn.ts`: `` fetch(`https://${region}.api.acme.dev/x`) ``. `src/client.ts`: `axios.create({ baseURL: "https://api.typeform.com" })`. `src/weather.test.ts`: `fetch("https://api.other-weather.dev")`. `vite.config.ts` with an address | Resend: one box from a package and an address, one relation with both facts (exact); the web address `nasa.gov` with two hosts and a dashed line from two files; GitHub from the catalog; Typeform by `baseURL` (`api.typeform.com`, a web address); no box for the link, the namespace, the local hosts, the comment, the text, JSX, a test, a configuration file; the entry `addresses whose host is not a fixed text` |
| `addresses-rust` | A crate with `reqwest`, `ureq`, `hyper`, `worker`, `serde_json`. `src/ai.rs`: `reqwest::Client::new().post("https://api.openai.com/v1/chat/completions")`. `src/space.rs`: `const BASE: &str = "https://api.nasa.gov";`, `client.get(format!("{BASE}/planetary/apod?date={day}"))`. `src/zip.rs`: `let url = format!("https://api.zippopotam.us/us/{zip}"); fetch_json(&url)`. `src/age.rs`: `let endpoint = with_query("https://api.agify.io/v1", &pairs); Http::get(endpoint)` and `std::env::var("AGIFY_API_KEY")`. `src/mail.rs`: `("https://api.zeptomail.com/v1.1/email", key)` in a `match`. `src/edge.rs`: `Fetch::Url(Url::parse("https://api.telegram.org/bot")?)`, `Request::builder().uri("https://hooks.slack.com/services")`. `src/card.rs`: `json!({ "url": "https://www.acme-org.dev" })`. A `#[cfg(test)] mod tests` and a `#[test]` function with addresses; `#[doc = "https://…"]`; `/// https://…` | OpenAI, ZeptoMail (a tuple: the catalog counts in each place), Telegram, Slack from the catalog; the web addresses `nasa.gov`, `api.zippopotam.us`, `agify.io` by the request rule (a constant, a `let` of `format!`, a call of `with_query`); no variable on `agify.io`, because a web address has no fact `variable` (D323); no box from `json!`, tests, doc |
| `addresses-go` | A Go module: `http.Get("https://api.stripe.com/v1/charges")`; `const baseURL = "https://api.postmarkapp.com"` and `http.NewRequest("POST", baseURL+"/email", body)`; `fmt.Sprintf("https://%s/x", host)` in `http.Get`; `client := &Client{BaseURL: "https://api.weather.gov"}`; a `_test.go` file with an address | Stripe and Postmark from the catalog with no package; the web address `weather.gov` by `BaseURL`; the entry for `%s`; no fact from the test |
| `addresses-own-host` | A Rust Worker `crates/api` with `wrangler.toml`: `main = "crates/api/build/index.js"`, `routes = [{ pattern = "shop.example.com", custom_domain = true }, "*.example.com/*"]`. A CLI crate `crates/cli` with `const DEFAULT: &str = "https://shop.example.com";` (in a `clap` default, no request call). A library `crates/agent-card` that `crates/api` uses, with `const BASE: &str = "https://shop.example.com/a2a";` and `json!({ "url": "https://example.com" })`. A crate `crates/status` with `reqwest::get("https://blog.example.com/feed")` | The line `cli` → `api` (dashed, `address shop.example.com`); no line from `agent-card` (the guard); `example.com` above the own host gives nothing; the sibling `blog.example.com` is reserved, so nothing; the route with `*` keeps the entry `Worker routes and custom domains` |
| `website-api-calls` | A JavaScript Worker `worker/` (`wrangler.jsonc`: `main: "src/index.ts"`, `assets.directory: "../web/dist"`); a Vite website `web/` with `src/forecast.ts` (`` fetch(`/api/forecast${q}`) ``), `src/list.ts` (`fetch("/api/items?limit=5")`), `src/admin.ts` (`send("PATCH", "/api/v1/items")`), `src/cdn.ts` (`fetch("//cdn.acme.dev/x.js")`). A package `combo/` with a website and a Worker in one App (`main: "worker/index.ts"`, `assets.directory: "./dist"`), `src/app.ts` with `fetch("/api/items")`. A Vite website `lonely/` that nothing serves, with `fetch("/api/x")` | The lines `web/src/forecast.ts` → `worker/src/index.ts` and `list.ts` → the same (dashed, `calls`); none from `admin.ts` and `cdn.ts`; the line inside `combo` (case 2); the entry `calls of a website to a path that no part of the map serves` at `lonely/` |
| `js-pattern-next` | The App of the table "Examples" of 22c (app router), a second App `legacy/` (pages router), `components/Form.tsx` with `fetch("/api/orders")`, `fetch("/api/missing")`, `app/api/broken/route.ts` with only `export * from "./x"`, and `vercel.json` with `crons: [{ path: "/api/orders", schedule: "0 5 * * *" }, { path: "/api/report", schedule: "0 6 * * *" }]` | Each page and route item and its label; the line `Form.tsx` → `app/api/orders/route.ts`; none for `/api/missing`; the entry `route files whose methods the map cannot read`; the `runs` line of the cron of `/api/orders` to the route file (exact), and of `/api/report` to the App |
| `js-pattern-astro` | An Astro website: `src/pages/index.astro`, `src/pages/blog/[slug].md`, `src/pages/about.html`, `src/pages/feed.xml.ts` (`export const GET`), `src/pages/api/search.ts` (`export async function get`), `src/pages/_draft.astro` | `/`, `/blog/[slug]`, `/about` (one item), `GET /feed.xml`, `GET /api/search`, none for `_draft` |
| `js-pattern-sveltekit` | A SvelteKit app: `src/routes/+page.svelte`, `src/routes/(app)/settings/+page.svelte`, `src/routes/items/[id=int]/+page.svelte`, `src/routes/api/items/+server.ts` (`GET`, `POST`, `fallback`), `src/routes/+layout.svelte` | `/`, `/settings`, `/items/[id=int]`, `GET`, `POST` and `ANY /api/items`; no item for the layout |
| `addresses-wrangler-vars` (slice 9) | A JavaScript Worker with `vars = { WEBHOOK_URL = "https://hooks.slack.com/services/T0/B0/X", SITE = "https://www.acme-site.dev", MODE = "live" }` and `fetch(env.WEBHOOK_URL, …)`; a second Worker with the same variable name and another value | Slack, with no path kept; no box for `SITE` (no request); `MODE` not read; the variable of the other Worker does not count |

The changed expected files: `jobs-vercel` of ticket 25 (no route file:
the line stays on the App), `js-one-time-helper` and `js-workspace` (the
page `/`), `wrangler-*` with a route (the entry of routes), and the
`"format": 4` of each `expected/map.json`; the lead checks them one by
one in the review.

## Slices

Each slice ends with `cargo xtask ci` and the browser tests green, and a
commit. Test first.

| # | Slice | What a person sees after it | Risk |
| --- | --- | --- | --- |
| 1 | **The hosts of the catalog.** `crates/model/catalog/hosts.txt` with the rows of `22b`, the five new targets and their package rows, the four words, the match, the longest prefix of the variables; each test of `22b`. | nothing | Low: data and a pure function. Check each host on a page of its service. |
| 2 | **The address facts of the JavaScript reader.** `AddressFact` in the boundary (03a) and the check of the core; what an address is, where a string does not count, the request names, the head, the bindings, the entry. The core does not use them yet. Unit tests of each form; the speed test of 1 000 files. | nothing | Medium: the head walk must stay linear. |
| 3 | **The address facts of the Rust and Go readers.** The strings in macros (`format!`, the first level of a macro only), the test modules, the attributes; Go composite literals and `fmt.Sprintf`. | nothing | Medium: the tokens of a macro. |
| 4 | **The address join and format 4.** `RouteFact` of the Wrangler reader; the own hosts and the guard; the steps of the join; the part `web-address` and the site; the facts `host` and `variable`; format 4; the committed pages of `22d`; the examples `addresses-*` (not `-vars`). | the committed map and `--json` show the addresses | Medium to high: each expected `map.json` changes once. |
| 5 | **The pages and routes of frameworks.** The eight patterns of `22c`, the route path, the methods, the entry; the line of a Vercel cron to its route; the examples `js-pattern-*`. | the pages in the committed map | Medium: the folder names of Next.js. |
| 6 | **The line from a website to its API.** `PathCallFact`, the servers, the match of a path, the lines and the entry; the example `website-api-calls`. | the dashed line on the first picture | Medium: the servers of case 2. |
| 7 | **The page.** The snapshot 6 (14a); the words `address` and `calls`; the line of the host in `Not known from the code`; the first 30 items and `<details>`; the size of 12g at most 180 000 bytes, with the order of 22d to find the bytes; the guide page "Read the map" with "Addresses and pages". Pictures in ink and paper at 1440 × 900 and 390 px: the first picture and the card of `nasa.gov` of `addresses-js`, the card of the App of `js-pattern-next` with `and N more` closed and open, the first picture of `website-api-calls`. | the release | Low to medium: the size (measure after each change). |
| 8 | **The committed map of ikarita and the README.** `ikarita map` on ikarita (the two general entries and the entry of `src/sharing/address.rs`, 22d), the README and `crates-io.md` say what is new, the speed measures of `22d` in this ticket. | the release text | Low. |
| 9 | **The Wrangler variables.** Moved to `0.1.0-alpha.9` (D329); not built here. `VarAddressFact`, the `AddressFact` with `variable`, their join; the example `addresses-wrangler-vars`. | an address in `vars` | Low to medium. |

## Checks

- Each test of `22a`, `22b` and `22c` "The tests".
- The size of the style and the script after each slice of the page: at
  most 180 000 bytes (D286, D317). Never minified.
- `ikarita map` of 1 000 JavaScript files of 5 KB in at most 1 second in
  the release build, with addresses and path calls; the Rust and Go
  measures of ticket 22 at most 5 % slower; the first picture of
  `example-fleet` in less than 300 ms (D318).
- The committed map of `example-shop` and `example-fleet` changes only in
  the general entries of the README (`shop.example.com` in
  `tools/sync` is a reserved name and no route serves it).

## Open questions for the owner

1. A web address as a box only through the request rule (D304, D305)?
2. One box for each site, or for each host (D306)?
3. The first 30 items of the list of pages, or no cap (D314)?
4. The Wrangler variables in this release, or later (D309)?

The answers of the lead at the build, until the owner answers:

1. The request rule as written: an unknown host counts only when it
   reaches a request call of the same file (D305).
2. One web address box for each site (D306).
3. The cap of 30 items with `<details>`, when the size of the page allows
   it (D314).
4. The Wrangler variables stay the last slice; the build makes it when
   each other slice is green (D309).
5. A line from a Worker to its own Next.js App through a variable such as
   `SITE_URL` is an idea for later; this release does not build it.

Each answer was decided by the lead while the owner slept; the owner has not confirmed it.

## Result

Slices 1 to 8 are built on `feat/alpha-8`; slice 9 moved to
`0.1.0-alpha.9` (D329). The owner's answers of 2026-12-18 added `Used for`
(D322), the variables by prefix (D323), the new lines of `Not known from
the code` (D324), the fold (D325), the fit when the card opens (D326) and
the skill at `map` (D327, D328). The last fix round of 2026-12-18: the card
keeps the zoom and the head of the frame stays in the stage (D331), the
wheel over the card scrolls the card (D332, issue 13), and a static file
of a framework has the path that the website serves (D333).

The measures, release build, on a computer with Apple silicon:

| Measure | Goal | Result |
| --- | --- | --- |
| `ikarita map --dry-run` of 1 000 JavaScript files of 5 KB, each with a constant address, a `fetch` of it, a `fetch` of a path and an import | at most 1 s | 0.21 to 0.23 s (1 010 parts: the files, the App, 7 web addresses) |
| The first picture of `example-fleet` (`speed.spec.js`, Chromium) | less than 300 ms | 18.7 ms |
| The style and the script | at most 180 000 bytes | 179 798 bytes (alpha.7: 174 466; 179 211 before D331 and D332) |
| The page of `example-fleet` with `example-fleet-before` | at most 465 000 bytes (D330) | 463 394 bytes |

The Rust and Go repositories of ticket 22 are not in this repository, so
the build did not measure them again; the readers add one test of the
first bytes of each string to a walk that they already make (22d, "The
speed").

The addresses, the website calls, the pages of frameworks and `Used for`
are in the release `0.1.0-alpha.8`, which is prepared and not published.
It adds no crate. The style and the script of a page are 179 798 bytes of
180 000, and the page of `example-fleet` is 463 396 bytes of 465 000. A
share of `0.1.0-alpha.7` holds a snapshot 5, and the test of the older
shares now locks one, so the view of `0.1.0-alpha.7` must open it (D263).

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [Services, databases and jobs](/build/tickets/25-services-and-jobs.md)
