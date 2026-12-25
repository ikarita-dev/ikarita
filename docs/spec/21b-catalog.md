---
type: Spec
title: "ikarita spec — the catalog of known packages"
description: "The one reviewed catalog that maps a package of npm, crates.io or Go modules to an outside service or a database engine in 0.1.0-alpha.7: where it lives, its format, the match of a package, the rules of review, its tests, how a contributor adds a row, and the first 58 targets with their exact package names. The second of four files on 0.1.0-alpha.7."
tags: [ikarita, spec, alpha-7]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-25T21:27:50+09:00" }
---

This file is the second of four files on `0.1.0-alpha.7`. [21a](/spec/21a-services-databases.md)
says how the readers and the core use the catalog. This file says what the
catalog is.

# Where it lives

The catalog is data, not code (D274). It is two text files in the crate
`ikarita-model`:

| File | One row for each |
| --- | --- |
| `crates/model/catalog/targets.txt` | target: an outside service or a database engine |
| `crates/model/catalog/packages.txt` | package (and variant) of one ecosystem that names a target |

- `ikarita-model` reads both files with `include_str!` and parses them
  once, at the first use, into a table of its own. Each reader and the
  core use this one table: a new language adds rows with its ecosystem,
  and no code (D274).
- No new crate and no new library: the format needs no TOML or JSON
  parser, so `ikarita-model` keeps its dependencies, and no crate needs a
  first publish by hand (16b, "A new crate").
- Reason for text with `|`: one row is one line, so a review sees one
  changed line, and a contributor needs no knowledge of a format.

# The format

Both files are UTF-8. A line that is empty or starts with `#` is a
comment. Each other line is a row: fields separated by `|`, with the
spaces around each field removed. `-` is an empty field.

`targets.txt`:

```text
# id          | role     | name     | word            | prefixes
stripe        | outside  | Stripe   | payment service | STRIPE_
postgresql    | data     | PostgreSQL | PostgreSQL database | POSTGRES_ PG
```

| Field | Rule |
| --- | --- |
| `id` | lowercase letters, digits and `-`, a letter first; unique in the file; the key of the stable name (`service:stripe`) |
| `role` | `outside` or `data` |
| `name` | the label of the box: the name of the service or the engine, as its owner writes it |
| `word` | the kind word of the box: one of the words of "The words" below |
| `prefixes` | the start of the names of the variables that belong to it by convention, separated by one space, or `-`; each is capitals, digits and `_` |

`packages.txt`:

```text
# ecosystem | package                    | variant  | lib    | target
npm         | stripe                     | -        | -      | stripe
crates      | async-stripe               | -        | stripe | stripe
crates      | sqlx                       | postgres | -      | postgresql
crates      | sqlx                       | -        | -      | -
```

| Field | Rule |
| --- | --- |
| `ecosystem` | `npm`, `crates`, `go`, `packagist` (31c, D572) or `rubygems` (27c, D408) |
| `package` | npm: a package name, a scope (`@sentry`) or a package with a subpath (`drizzle-orm/pg-core`); crates: a package name of crates.io; go: a module path or a family of import paths |
| `variant` | crates: one feature; npm: a Prisma provider for `@prisma/client`; rubygems: an adapter of `config/database.yml` for `activerecord`, or a `delivery_method` for `actionmailer`; packagist: a service of `aws/aws-sdk-php`, or an engine of a framework; pypi: an extra, a service of `boto3`, or an engine of a framework; else `-` |
| `lib` | crates: the name of the library in the code, only when it is not the package name with `-` changed to `_`; rubygems: the constant of the gem (`Aws::S3`), on each row; packagist: the namespace (`Aws\S3`), on each row except an extension of PHP; pypi: the name of the import (`google.genai`), on each row; else `-` |
| `target` | the `id` of a target, or `-`: a package that is a database library but names no engine without a variant (21a, "A dependency that names no engine") |

The rows are sorted by `ecosystem`, then `package`, then `variant` (`-`
last), in byte order. A test fails on a row out of order.

## The words

The kind word of a target is one of this closed list, so that the boxes
of one repository use the same words:

| Word | Role |
| --- | --- |
| `payment service` | outside |
| `email service` | outside |
| `e-mail server` | outside: only `smtp` |
| `SMS service` | outside |
| `AI service` | outside |
| `object storage` | outside |
| `media service` | outside |
| `sign-in service` | outside |
| `backend service` | outside |
| `error tracking` | outside |
| `analytics service` | outside |
| `search service` | outside |
| `queue service` | outside |
| `job service` | outside |
| `message broker` | outside |
| `realtime service` | outside |
| `experiment tracking` | outside |
| `<name> database` | data: the name of the target and the word `database` (`PostgreSQL database`) |

A new word is a change of this file and of the words of the page (21d).

# The match

The match takes a `PackageFact` (21a) and gives one row or none (D275):

1. Take the rows of the same `ecosystem`.
2. Keep each row whose `package` is equal to the name of the fact, or is
   at its start and followed by `/` in the name. So `@sentry` matches
   `@sentry/node`; `github.com/stripe/stripe-go` matches
   `github.com/stripe/stripe-go/v82/customer`; `drizzle-orm/pg-core`
   matches `drizzle-orm/pg-core`, and `drizzle-orm` matches no row.
3. Keep each row whose `variant` is `-` or is in the `variants` of the
   fact.
4. Take the row with the longest `package`; among those, a row with a
   variant before a row with `-`; among those, the first in the file.

When several variants of one package match (`sqlx` with `postgres` and
`sqlite`), the fact gives one relation to each target: the match gives
each row with a variant that the fact has, and the row with `-` only when
no row with a variant matches. The test of 21a covers this case.

- **No row for Cloudflare.** A package that reaches a data store of a
  Wrangler file (`drizzle-orm/d1`, `@cloudflare/…`) has no row: the
  Wrangler reader already gives that data store (06b).
- **No row for a schema builder that serves several engines.**
  `drizzle-orm/sqlite-core` also builds the schema of D1 and of libSQL,
  so it has no row; the driver subpath (`drizzle-orm/better-sqlite3`) has
  one.

# The review of a row

A row is correct when each of these is true. The reviewer of the pull
request checks them, and the tests check what they can:

1. The package is the official package of the service, or a package that
   only talks to that service or engine. A general HTTP client
   (`axios`, `reqwest`), an authentication library that the app runs
   itself (`better-auth`, `next-auth`) and a framework (`ai` of Vercel)
   have no row: they do not name one service. An SMTP library
   (`nodemailer`, `lettre`) has a row: it sends e-mails and does nothing
   else. Its target is `smtp`; the map does not know the host (D846).
2. The name is exact: the name on the registry, in its case. The pull
   request gives the address of the package on npm, crates.io or
   pkg.go.dev.
3. The target exists, its word is in the list, and its name is the name
   that its owner uses.
4. A service that is also a database of its own (Supabase, Firebase) is an
   outside service: its package reaches more than a database.
5. A self-hosted service (Meilisearch, RabbitMQ) is still an outside
   service: it runs outside the code of the repository.

# The tests

In `ikarita-model`:

- The two files parse with no error; each field has its form; each `id`
  is unique; each `target` of a package row is an `id` or `-`; each target
  has at least one package row; the rows are in order; each word is in the
  list; no row of `npm` names a package of the list of Cloudflare packages
  above.
- The match: each example of "The match"; a scope; a Go family with a
  major version; a variant; the longest row; two variants.
- A golden test: the number of targets and of package rows is in the
  test, so a change of the catalog is a visible change of the test.

# How a contributor adds a row

The guide of the site (page "Read the map", "Outside services") and
`CONTRIBUTING` say:

1. Find the exact name of the package on its registry.
2. Add one line to `packages.txt`, in its place in the order. When the
   service is new, add one line to `targets.txt` with a word of the list.
3. Run `cargo xtask ci`. The test of the catalog says what is wrong.
4. In the pull request, give the address of the package and one sentence:
   what the package talks to.

A new language adds its ecosystem to the list of `ecosystem`, its rows,
and the reader that gives its `PackageFact`s (21a). The core and the page
do not change.

**Ruby** (`0.1.0-alpha.13`, D408 to D410, D434) added the ecosystem
`rubygems` with 52 rows (45 gems and 7 rows of `activerecord`) and the
three targets of sign-in above; the rows are in 27c, "The first rows". The
test checks that each `rubygems` row has a `lib`.

**Python** (D624) added the ecosystem `pypi` with 162 rows and 16 targets:
the vector databases, five more engines, `ollama`, `opensearch` and the two
services of `experiment tracking` (32d).

**PHP** (`0.1.0-alpha.20`, D572) added the ecosystem `packagist` with 103
rows for 84 packages and extensions; the rows are in 31c, "The first rows".

**The SMTP libraries** (D846) added the target `smtp` with 10 rows: `lettre`
and `mail-send`; `github.com/jordan-wright/email`,
`github.com/wneessen/go-mail` and `gopkg.in/gomail.v2`; `nodemailer`;
`phpmailer/phpmailer`; `aiosmtplib`, `fastapi-mail` and `flask-mail`. An app
that sends e-mails with the standard library of its language (`net/smtp` of
Go, `smtplib` of Python) has no row: no package of a manifest says it.

**The e-mails of Rails** (D885) added 16 rows and the targets `mailjet` and
`brevo` (`email service`; `MAILJET_`, `BREVO_`). `actionmailer`
(`ActionMailer::Base`) has one row for each `delivery_method` of a known
service: `mailgun`, `mailjet` and `mailjet_api`, `postmark`, `resend`,
`sendgrid_actionmailer`, `ses`, `ses_v2` and `sesv2`; `smtp` gives the target
`smtp`. It has no row with `-`: with no known method the map says nothing.
The gems are `aws-actionmailer-ses`, `brevo`, `mailgun_rails`, `mailjet`,
`postmark-rails` and `sendgrid-actionmailer`. The names of the methods come
from the README of each gem, read on 2026-12-25.

# The first catalog

The first catalog has **58 targets** (51 outside services and 7 database
engines) and **177 package rows** (173 rows with a target, and the 4 rows
with the target `-` below). Each name below is the exact name on its
registry. A build worker copies these tables into the two files.

## Outside services

| id | Name | Word | Prefixes | npm | crates | go |
| --- | --- | --- | --- | --- | --- | --- |
| `stripe` | Stripe | payment service | `STRIPE_` | `stripe`, `@stripe/stripe-js`, `@stripe/react-stripe-js` | `async-stripe` (lib `stripe`) | `github.com/stripe/stripe-go` |
| `paddle` | Paddle | payment service | `PADDLE_` | `@paddle/paddle-node-sdk`, `@paddle/paddle-js` | | |
| `lemon-squeezy` | Lemon Squeezy | payment service | `LEMONSQUEEZY_` `LEMON_SQUEEZY_` | `@lemonsqueezy/lemonsqueezy.js` | | |
| `paypal` | PayPal | payment service | `PAYPAL_` | `@paypal/paypal-server-sdk`, `@paypal/paypal-js`, `@paypal/react-paypal-js` | | |
| `resend` | Resend | email service | `RESEND_` | `resend` | `resend-rs` | `github.com/resend/resend-go` |
| `sendgrid` | SendGrid | email service | `SENDGRID_` | `@sendgrid/mail` | | `github.com/sendgrid/sendgrid-go` |
| `postmark` | Postmark | email service | `POSTMARK_` | `postmark` | | |
| `mailgun` | Mailgun | email service | `MAILGUN_` | `mailgun.js` | | `github.com/mailgun/mailgun-go` |
| `amazon-ses` | Amazon SES | email service | `SES_` | `@aws-sdk/client-ses`, `@aws-sdk/client-sesv2` | `aws-sdk-ses`, `aws-sdk-sesv2` | `github.com/aws/aws-sdk-go-v2/service/ses`, `github.com/aws/aws-sdk-go-v2/service/sesv2` |
| `zeptomail` | ZeptoMail | email service | `ZEPTOMAIL_` | `zeptomail` | | |
| `twilio` | Twilio | SMS service | `TWILIO_` | `twilio` | | `github.com/twilio/twilio-go` |
| `vonage` | Vonage | SMS service | `VONAGE_` | `@vonage/server-sdk` | | |
| `openai` | OpenAI | AI service | `OPENAI_` | `openai`, `@ai-sdk/openai` | `async-openai` | `github.com/openai/openai-go`, `github.com/sashabaranov/go-openai` |
| `anthropic` | Anthropic | AI service | `ANTHROPIC_` | `@anthropic-ai/sdk`, `@ai-sdk/anthropic` | | `github.com/anthropics/anthropic-sdk-go` |
| `google-gemini` | Google Gemini | AI service | `GEMINI_` `GOOGLE_GENERATIVE_AI_` | `@google/genai`, `@google/generative-ai`, `@ai-sdk/google` | | `google.golang.org/genai` |
| `mistral` | Mistral AI | AI service | `MISTRAL_` | `@mistralai/mistralai`, `@ai-sdk/mistral` | | |
| `cohere` | Cohere | AI service | `COHERE_` `CO_API_KEY` | `cohere-ai` | | |
| `groq` | Groq | AI service | `GROQ_` | `groq-sdk`, `@ai-sdk/groq` | | |
| `replicate` | Replicate | AI service | `REPLICATE_` | `replicate` | | |
| `hugging-face` | Hugging Face | AI service | `HF_` `HUGGINGFACE_` | `@huggingface/inference` | | |
| `s3` | S3 storage | object storage | `AWS_` `S3_` | `@aws-sdk/client-s3` | `aws-sdk-s3`, `rust-s3` (lib `s3`) | `github.com/aws/aws-sdk-go-v2/service/s3`, `github.com/minio/minio-go` |
| `google-cloud-storage` | Google Cloud Storage | object storage | `GCS_` | `@google-cloud/storage` | | `cloud.google.com/go/storage` |
| `azure-blob-storage` | Azure Blob Storage | object storage | `AZURE_STORAGE_` | `@azure/storage-blob` | | |
| `vercel-blob` | Vercel Blob | object storage | `BLOB_` | `@vercel/blob` | | |
| `uploadthing` | UploadThing | object storage | `UPLOADTHING_` | `uploadthing` | | |
| `cloudinary` | Cloudinary | media service | `CLOUDINARY_` | `cloudinary` | | |
| `clerk` | Clerk | sign-in service | `CLERK_` | `@clerk` (scope) | | |
| `auth0` | Auth0 | sign-in service | `AUTH0_` | `auth0`, `@auth0` (scope) | | |
| `workos` | WorkOS | sign-in service | `WORKOS_` | `@workos-inc` (scope) | | |
| `google-sign-in` | Google sign-in | sign-in service | `GOOGLE_OAUTH_` | | | |
| `x-sign-in` | X sign-in | sign-in service | `TWITTER_` `X_CLIENT_` `X_API_` | | | |
| `facebook-sign-in` | Facebook sign-in | sign-in service | `FACEBOOK_` `FB_` | | | |
| `supabase` | Supabase | backend service | `SUPABASE_` | `@supabase` (scope) | | |
| `firebase` | Firebase | backend service | `FIREBASE_` | `firebase`, `firebase-admin` | | `firebase.google.com/go` |
| `sentry` | Sentry | error tracking | `SENTRY_` | `@sentry` (scope) | `sentry` | `github.com/getsentry/sentry-go` |
| `bugsnag` | Bugsnag | error tracking | `BUGSNAG_` | `@bugsnag` (scope) | | |
| `rollbar` | Rollbar | error tracking | `ROLLBAR_` | `rollbar` | | |
| `posthog` | PostHog | analytics service | `POSTHOG_` | `posthog-js`, `posthog-node` | | `github.com/posthog/posthog-go` |
| `segment` | Segment | analytics service | `SEGMENT_` | `@segment/analytics-node`, `@segment/analytics-next` | | |
| `mixpanel` | Mixpanel | analytics service | `MIXPANEL_` | `mixpanel`, `mixpanel-browser` | | |
| `amplitude` | Amplitude | analytics service | `AMPLITUDE_` | `@amplitude/analytics-browser`, `@amplitude/analytics-node` | | |
| `vercel-analytics` | Vercel Analytics | analytics service | `-` | `@vercel/analytics` | | |
| `algolia` | Algolia | search service | `ALGOLIA_` | `algoliasearch` | | `github.com/algolia/algoliasearch-client-go` |
| `meilisearch` | Meilisearch | search service | `MEILI_` `MEILISEARCH_` | `meilisearch` | `meilisearch-sdk` | `github.com/meilisearch/meilisearch-go` |
| `typesense` | Typesense | search service | `TYPESENSE_` | `typesense` | | |
| `elasticsearch` | Elasticsearch | search service | `ELASTIC_` `ELASTICSEARCH_` | `@elastic/elasticsearch` | `elasticsearch` | `github.com/elastic/go-elasticsearch` |
| `amazon-sqs` | Amazon SQS | queue service | `SQS_` | `@aws-sdk/client-sqs` | `aws-sdk-sqs` | `github.com/aws/aws-sdk-go-v2/service/sqs` |
| `qstash` | Upstash QStash | queue service | `QSTASH_` | `@upstash/qstash` | | |
| `inngest` | Inngest | job service | `INNGEST_` | `inngest` | | |
| `trigger-dev` | Trigger.dev | job service | `TRIGGER_` | `@trigger.dev/sdk` | | |
| `rabbitmq` | RabbitMQ | message broker | `RABBITMQ_` `AMQP_` | `amqplib` | `lapin` | `github.com/rabbitmq/amqp091-go` |
| `kafka` | Kafka | message broker | `KAFKA_` | `kafkajs` | `rdkafka` | `github.com/segmentio/kafka-go` |
| `pusher` | Pusher | realtime service | `PUSHER_` | `pusher`, `pusher-js` | | |
| `ably` | Ably | realtime service | `ABLY_` | `ably` | | |

Two notes for the owner:

- **`s3` is named `S3 storage`, not Amazon S3.** The S3 client reaches
  each storage with the S3 API: Amazon S3, Cloudflare R2, MinIO. The
  address is configuration, so the code does not say which one. The card
  says it (21d).
- `AWS_` is a prefix of `s3` only; the other AWS targets have their own
  prefix, so `AWS_REGION` shows on the card of `S3 storage` and not on
  three cards.

## Database engines

| id | Name (word: `<name> database`) | Prefixes | npm | crates | go |
| --- | --- | --- | --- | --- | --- |
| `postgresql` | PostgreSQL | `DATABASE_URL` `POSTGRES_` `PG` | `pg`, `postgres`, `@neondatabase/serverless`, `@vercel/postgres`, `drizzle-orm/pg-core`, `drizzle-orm/node-postgres`, `drizzle-orm/postgres-js`, `drizzle-orm/neon-http`, `drizzle-orm/neon-serverless`, `drizzle-orm/vercel-postgres`, `@prisma/client` with `postgresql` | `tokio-postgres`, `postgres`, `deadpool-postgres`, `sqlx` with `postgres`, `diesel` with `postgres`, `sea-orm` with `sqlx-postgres` | `github.com/jackc/pgx`, `github.com/lib/pq`, `gorm.io/driver/postgres` |
| `mysql` | MySQL | `MYSQL_` | `mysql2`, `mysql`, `@planetscale/database`, `drizzle-orm/mysql-core`, `drizzle-orm/mysql2`, `drizzle-orm/planetscale-serverless`, `@prisma/client` with `mysql` | `mysql_async`, `mysql`, `sqlx` with `mysql`, `diesel` with `mysql`, `sea-orm` with `sqlx-mysql` | `github.com/go-sql-driver/mysql`, `gorm.io/driver/mysql` |
| `sqlite` | SQLite | `SQLITE_` | `better-sqlite3`, `sqlite3`, `drizzle-orm/better-sqlite3`, `drizzle-orm/bun-sqlite`, `@prisma/client` with `sqlite` | `rusqlite`, `sqlx` with `sqlite`, `diesel` with `sqlite`, `sea-orm` with `sqlx-sqlite` | `github.com/mattn/go-sqlite3`, `modernc.org/sqlite`, `github.com/glebarez/sqlite`, `gorm.io/driver/sqlite` |
| `libsql` | libSQL | `LIBSQL_` `TURSO_` | `@libsql/client`, `drizzle-orm/libsql` | `libsql` | `github.com/tursodatabase/libsql-client-go` |
| `mongodb` | MongoDB | `MONGODB_` `MONGO_` | `mongodb`, `mongoose`, `@prisma/client` with `mongodb` | `mongodb` | `go.mongodb.org/mongo-driver` |
| `redis` | Redis | `REDIS_` `UPSTASH_REDIS_` | `redis`, `ioredis`, `@upstash/redis` | `redis`, `fred` | `github.com/redis/go-redis`, `github.com/gomodule/redigo` |
| `sql-server` | SQL Server | `MSSQL_` `SQLSERVER_` | `mssql`, `tedious`, `@prisma/client` with `sqlserver` | `tiberius` | `github.com/microsoft/go-mssqldb` |

The rows with the target `-` (a database library that names no engine by
itself): crates `sqlx`, `diesel`, `sea-orm`; npm `@prisma/client`.

- A prefix matches each name that starts with it, so `DATABASE_URL` also
  matches `DATABASE_URL_UNPOOLED`. `DATABASE_URL` is on `postgresql` only, because the
  examples of Prisma, Drizzle and sqlx for PostgreSQL use it; on another
  engine it is still a `variable` when the file that uses the package
  reads it.
- `PG` matches `PGHOST`, `PGUSER` and the other variables of `libpq`.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D273, D846 | The review of a row |
| D274 | Where it lives; The format; How a contributor adds a row |
| D275 | The match |
| D276, D277 | The first catalog |

# Related

- [Outside services and databases from known packages](/spec/21a-services-databases.md)
- [The card, the pictures and the pages](/spec/21d-services-view.md)
- [The rules of a reader](/spec/03g-reader-rules.md)
- [Services and jobs (build ticket)](/build/tickets/25-services-and-jobs.md)
