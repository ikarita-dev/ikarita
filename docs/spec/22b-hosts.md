---
type: Spec
title: "ikarita spec — the hosts of the catalog"
description: "The third file of the catalog in 0.1.0-alpha.8: hosts.txt maps the host of an address to the same targets as the packages, so that a package and an address of one service give one box. Its format, the match with one-label wildcards, the review (only hosts that serve an API), the tests, the five new targets and four new words, the first 95 host rows and the 14 hosts that are never a service. The second of four files on 0.1.0-alpha.8."
tags: [ikarita, spec, alpha-8]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-25T10:05:00+09:00" }
---

This file is the second of four files on `0.1.0-alpha.8`.
[22a](/spec/22a-addresses.md) says how the readers and the core use the
hosts. This file says what the hosts of the catalog are. It extends the
catalog of [21b](/spec/21b-catalog.md); each rule of 21b that this file
does not change still holds.

# Where it lives

A third text file in the crate `ikarita-model`, next to the two files of
21b (D303):

| File | One row for each |
| --- | --- |
| `crates/model/catalog/targets.txt` | target (21b) |
| `crates/model/catalog/packages.txt` | package (21b) |
| `crates/model/catalog/hosts.txt` | host, or family of hosts, of one target; or a host that is never a service |

`ikarita-model` reads it with `include_str!`, as the other two, into the
same table. Reason for a third file and not a column of `packages.txt`:
a host has no ecosystem, and one service has several hosts and several
packages; one row on one line keeps a review to one line.

# The format

The rules of 21b, "The format", hold. `hosts.txt`:

```text
# host                        | target
api.stripe.com                | stripe
email.*.amazonaws.com         | amazon-ses
*.supabase.co                 | supabase
www.w3.org                    | -
```

| Field | Rule |
| --- | --- |
| `host` | lowercase labels of letters, digits and `-`, separated by `.`; a label can be `*`, which matches exactly one label; at least two labels that are not `*`, and the last label is not `*` |
| `target` | the `id` of a target, or `-`: a host that is never a service (the last section of this file) |

The rows are sorted by `target` (`-` last), then by `host`, in byte order.
A test fails on a row out of order and on a host that two rows name.

# The match

The match takes a host (already in lowercase) and gives one row or none
(D303):

1. Keep each row whose `host` has as many labels as the host, and whose
   each label is equal to the label of the host at the same place, or is
   `*`.
2. Take the row with the most labels that are not `*`; among those, the
   first in the file.

So `qstash.upstash.io` matches `qstash.upstash.io` (Upstash QStash) and
not `*.upstash.io` (Redis); `generativelanguage.googleapis.com` matches
Google Gemini and not `*.googleapis.com`; `api.us.auth0.com` matches
`*.*.auth0.com`. A `*` is one label so that `*.acme.com` never matches
`acme.com` and never matches a host of another owner that ends with the
same text (`evilacme.com`).

# The review of a row

A row is correct when each of these is true. The reviewer of the pull
request checks them; the tests check what they can.

1. **The host serves an API, an upload, a script or an event feed of the
   service, and nothing that a person reads.** No home page
   (`stripe.com`, `www.youtube.com`), no page of documents
   (`docs.stripe.com`), no dashboard (`dashboard.stripe.com`). Reason: a
   host of the catalog counts in each place of the code, also when no
   request call is near (22a, "The request rule"); a string with a home
   page is often a link for a person, and a link must never make a box.
2. **The host belongs to one service.** A host of a general platform that
   serves many products of one owner (`*.googleapis.com`) goes to the
   target of that owner (`google`), and each more exact host to its own
   target (`storage.googleapis.com` to Google Cloud Storage).
3. **The pull request gives a public page of the service** that names
   the host (the reference of its API).
4. A self-hosted service has no host row: its host is the owner's own.

# The tests

In `ikarita-model`, with the tests of 21b:

- `hosts.txt` parses with no error; each field has its form; each
  `target` is an `id` or `-`; the rows are in order; no host is twice.
- Each target has at least one row in `packages.txt` **or** in
  `hosts.txt` (21b asked for a package row; `cloudflare-turnstile` has no
  package).
- The match: each example of "The match"; a host with fewer or more labels
  than a row; two rows of the same rank.
- The golden test of 21b gets the number of host rows.

# How a contributor adds a row

As 21b, "How a contributor adds a row", with `hosts.txt`: one line in
its place in the order, and in the pull request the address of the page
of the service that names the host.

# The changes of the targets

**Five new targets** (D303), each with an existing role and a word:

| id | Name | Word | Prefixes | npm | crates | go |
| --- | --- | --- | --- | --- | --- | --- |
| `google` | Google APIs | cloud service | `GOOGLE_` | `googleapis`, `google-auth-library` | | `google.golang.org/api` |
| `github` | GitHub | code hosting service | `GITHUB_` `GH_` | `@octokit` (scope), `octokit` | `octocrab` | `github.com/google/go-github` |
| `cloudflare-turnstile` | Cloudflare Turnstile | bot check service | `TURNSTILE_` | | | |
| `slack` | Slack | chat service | `SLACK_` | `@slack/web-api`, `@slack/webhook`, `@slack/bolt` | `slack-morphism` | `github.com/slack-go/slack` |
| `telegram` | Telegram | chat service | `TELEGRAM_` | `telegraf`, `grammy`, `node-telegram-bot-api` | `teloxide`, `frankenstein` | `github.com/go-telegram-bot-api/telegram-bot-api`, `github.com/go-telegram/bot` |

**Four new words** in the closed list of 21b, "The words", all for the
role `outside`: `cloud service`, `code hosting service`, `bot check
service`, `chat service`. The page takes the word of a part from the
map data (02a), so a new word needs no change of the page.

**The longest prefix** (a change of 21a, "The facts of a service and a
database"): when the prefixes of two targets match the name of one
variable, only the target with the longest matching prefix gets it as
`variable-by-name`. So `GOOGLE_GENERATIVE_AI_API_KEY` goes to Google
Gemini only, and `GOOGLE_CLIENT_ID` to Google APIs.

So the catalog has **63 targets** (56 outside services and 7 database
engines), **196 package rows** (177 and the 19 above; 192 with a target) and **109 host
rows** (95 with a target and 14 with `-`; D320). The build worker checks each
name on its registry and each host on a page of its service while it
copies these tables.

# The first host rows

The hosts of each target. A target of 21b that is not in this table has
no host row: its service has no fixed host that only serves an API
(Vercel Analytics, Elasticsearch, RabbitMQ, Kafka), or it is a database
engine whose address is a connection string (22a).

| Target | Hosts |
| --- | --- |
| `stripe` | `api.stripe.com`, `files.stripe.com`, `js.stripe.com` |
| `paddle` | `api.paddle.com`, `sandbox-api.paddle.com` |
| `lemon-squeezy` | `api.lemonsqueezy.com` |
| `paypal` | `api-m.paypal.com`, `api-m.sandbox.paypal.com` |
| `resend` | `api.resend.com` |
| `sendgrid` | `api.sendgrid.com` |
| `postmark` | `api.postmarkapp.com` |
| `mailgun` | `api.mailgun.net`, `api.eu.mailgun.net` |
| `amazon-ses` | `email.*.amazonaws.com` |
| `zeptomail` | `api.zeptomail.com`, `api.zeptomail.eu`, `api.zeptomail.in` |
| `twilio` | `api.twilio.com`, `verify.twilio.com`, `messaging.twilio.com`, `conversations.twilio.com` |
| `vonage` | `api.nexmo.com`, `rest.nexmo.com` |
| `openai` | `api.openai.com` |
| `anthropic` | `api.anthropic.com` |
| `google-gemini` | `generativelanguage.googleapis.com` |
| `mistral` | `api.mistral.ai` |
| `cohere` | `api.cohere.com`, `api.cohere.ai` |
| `groq` | `api.groq.com` |
| `replicate` | `api.replicate.com` |
| `hugging-face` | `api-inference.huggingface.co`, `router.huggingface.co` |
| `s3` | `s3.amazonaws.com`, `s3.*.amazonaws.com`, `*.s3.amazonaws.com`, `*.s3.*.amazonaws.com`, `*.r2.cloudflarestorage.com`, `*.eu.r2.cloudflarestorage.com` |
| `google-cloud-storage` | `storage.googleapis.com` |
| `azure-blob-storage` | `*.blob.core.windows.net` |
| `vercel-blob` | `blob.vercel-storage.com`, `*.public.blob.vercel-storage.com` |
| `uploadthing` | `api.uploadthing.com`, `utfs.io`, `*.ufs.sh` |
| `cloudinary` | `api.cloudinary.com`, `res.cloudinary.com` |
| `clerk` | `api.clerk.com` |
| `auth0` | `*.auth0.com`, `*.*.auth0.com` |
| `workos` | `api.workos.com` |
| `supabase` | `*.supabase.co` |
| `firebase` | `firestore.googleapis.com`, `identitytoolkit.googleapis.com`, `securetoken.googleapis.com`, `fcm.googleapis.com`, `*.firebaseio.com`, `*.*.firebasedatabase.app` |
| `sentry` | `*.ingest.sentry.io`, `*.ingest.us.sentry.io`, `*.ingest.de.sentry.io` |
| `bugsnag` | `notify.bugsnag.com`, `sessions.bugsnag.com` |
| `rollbar` | `api.rollbar.com` |
| `posthog` | `us.i.posthog.com`, `eu.i.posthog.com`, `app.posthog.com` |
| `segment` | `api.segment.io` |
| `mixpanel` | `api.mixpanel.com`, `api-eu.mixpanel.com` |
| `amplitude` | `api2.amplitude.com`, `api.eu.amplitude.com` |
| `algolia` | `*.algolia.net`, `*.algolianet.com` |
| `meilisearch` | `*.*.meilisearch.io` (a project host has a region label: `ms-…-1234.fra.meilisearch.io`) |
| `typesense` | `*.a1.typesense.net` |
| `amazon-sqs` | `sqs.*.amazonaws.com` |
| `qstash` | `qstash.upstash.io` |
| `inngest` | `api.inngest.com`, `inn.gs` |
| `trigger-dev` | `api.trigger.dev` |
| `pusher` | `*.pusher.com` |
| `ably` | `rest.ably.io`, `realtime.ably.io` |
| `redis` | `*.upstash.io` (the REST API of Upstash Redis) |
| `google` | `www.googleapis.com`, `oauth2.googleapis.com`, `*.googleapis.com` |
| `google-sign-in` | `accounts.google.com` |
| `github` | `api.github.com`, `uploads.github.com` |
| `cloudflare-turnstile` | `challenges.cloudflare.com` |
| `slack` | `hooks.slack.com` |
| `telegram` | `api.telegram.org` |

Notes for the review:

- `*.r2.cloudflarestorage.com` goes to `s3` (S3 storage): the S3 API of
  R2. A bucket of a Wrangler file is a data store (06b), not this row.
- `accounts.google.com` is a page that a person sees at sign-in. The code
  names it only to start the sign-in of Google, so it is a service of its
  own, `Google sign-in` (D847).
- `*.pusher.com` is wider than rule 1 wants (`dashboard.pusher.com`);
  the hosts of the API (`api-mt1.pusher.com`) differ by cluster, and a
  label cannot hold a `*` in part. The doubt is small: a link to the
  dashboard of Pusher in code is rare.
- `slack.com` and `discord.com` serve an API and a home page on one host,
  so they have no row; `hooks.slack.com` has one. An address of
  `slack.com` in a request call still gives the web address `slack.com`.

## The hosts that are never a service

The target `-`: a name of a namespace or a schema, which code writes as an
address and never calls. Such a host gives no part, also in a request
call:

`www.w3.org`, `w3.org`, `schema.org`, `json-schema.org`,
`json.schemastore.org`, `schemas.openid.net`, `schemas.xmlsoap.org`,
`schemas.microsoft.com`, `purl.org`, `xmlns.com`, `ns.adobe.com`,
`opensource.org`, `spdx.org`, `creativecommons.org`.

The lead did not put `github.com` here: a call to `github.com` in a
request call is a real call (a file of a release), and the request rule
already leaves out each link to a repository.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D273, D274 | Where it lives; The review of a row |
| D303 | Where it lives; The match; The first host rows; The changes of the targets |

# Related

- [Outside services found by an address](/spec/22a-addresses.md)
- [The catalog of known packages](/spec/21b-catalog.md)
- [Outside services and databases from known packages](/spec/21a-services-databases.md)
- [Addresses and pages (build ticket)](/build/tickets/26-addresses-and-pages.md)
