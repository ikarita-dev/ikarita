---
type: Ticket
title: "Services, databases and jobs"
description: "Builds 0.1.0-alpha.7: the catalog of known packages, the package and variable facts of the readers, the outside services and the databases outside Cloudflare that the core joins from them, the jobs of Wrangler and vercel.json, their card with what is not known, and their committed pages; in seven slices that each pass all tests."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["24"]
x-ikarita-milestone: "0.1.0-alpha.7"
tags: [ikarita, build, alpha-7]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-18T09:19:59+09:00" }
---

## Question

Build the roles Data (a database outside Cloudflare), Outside service and
Job of D204 (D213, D272 to D289), so that the map shows the services
that a repository uses through known packages, its databases and its
declared jobs, with the lines from the code that uses them, and says
openly what the code does not show.

This is step 25 of [the build order](/spec/16c-build-order.md). The lead
reviews the spec before the build starts.

## Spec files

- [Outside services and databases from known packages](/spec/21a-services-databases.md) (`21a`)
- [The catalog of known packages](/spec/21b-catalog.md) (`21b`)
- [The jobs](/spec/21c-jobs.md) (`21c`)
- [Services, databases and jobs on the card, the pictures and the pages](/spec/21d-services-view.md) (`21d`)
- The sections of `02a`, `02b`, `02c`, `02d`, `03a`, `06a`, `08a`, `09a`,
  `09c`, `12e`, `12g` and `14a` that name `21a` to `21d`.

## Blocked by

- [The folder map](/build/tickets/24-folder-map.md): the release
  `0.1.0-alpha.6`.

## The smallest good release

`0.1.0-alpha.7` is the services and databases of known packages, the
declared jobs, their card and their pages (D213). What waits is in `21d`,
"What waits for `0.1.0-alpha.8`". When the release grows too large, the
lead moves the last slice of the page words or the `vercel.json` crons to
`0.1.0-alpha.8` (small releases, D213).

## New example repositories

Made by the build worker, each with its `expected/` files (03b):

| Example | What it holds | What it proves |
| --- | --- | --- |
| `services-catalog` | `web/`: a Vite website with `stripe` and `@stripe/stripe-js` in `dependencies`, `posthog-js` in `devDependencies`, `nodemailer` in `dependencies`; `web/src/pay.ts` imports `stripe` and reads `process.env.STRIPE_SECRET_KEY`; `web/src/track.ts` imports `posthog-js` and reads `import.meta.env.VITE_POSTHOG_KEY`; `web/src/mail.ts` imports `nodemailer`; `web/vite.config.ts` imports `@sentry/vite-plugin` (left out). `crates/api/`: a crate with `async-stripe` (no rename) and `sqlx = { features = ["postgres", "runtime-tokio"] }`, a module `billing` with `use stripe::Client;` and `std::env::var("STRIPE_SECRET_KEY")`, and a module `db` with `sqlx::PgPool` and `env::var("DATABASE_URL")`. `tools/mailer/`: a Go module with `require github.com/sendgrid/sendgrid-go v3.16.0+incompatible`, a package that imports `github.com/sendgrid/sendgrid-go` and calls `os.Getenv("SENDGRID_API_KEY")` | One Stripe box from two ecosystems and three packages; PostHog from a development list through an import; no box for `nodemailer`; a left-out configuration file gives nothing; the extern name `stripe`; the feature `postgres`; a Go family; `variable` and `variable-by-name`; the lines on the first picture (`crates/`, `web`, `tools/mailer`) and inside each App |
| `services-prisma` | Two Apps: `a/` with `@prisma/client` and `a/prisma/schema.prisma` (`provider = "postgresql"`), and `b/` with `@prisma/client` and two schemas of different providers | The provider as a variant; the entry `Prisma schemas with no single provider`; one PostgreSQL box for the repository |
| `services-no-engine` | A crate with `sqlx` with no database feature, and a crate with `sqlx` with `sqlite` and `postgres` | The entry `database packages that do not name their engine`; two targets from one dependency |
| `jobs-wrangler` | A Rust Worker with `[triggers] crons = ["0 3 * * *", "*/15 * * * *"]`, `[env.staging.triggers] crons = []`, `[env.test]` with no triggers, a consumer of `orders` and a producer of `orders` in a second Worker in JavaScript whose `main` file has `export default { fetch, queue }` | One cron job with two schedules and two environments; one consumer job; `runs scheduled` to the crate, `runs queue` to the file; `consumes` to `queue:orders`; the JavaScript handlers |
| `jobs-vercel` | `apps/web/vercel.json` with two crons, two schedules of one path; a root `vercel.json` that cannot be read | Two jobs; the line to the App; the entry `vercel.json files that cannot be read` |
| `variables-forms` | One file for each form of a variable in each language, and each form that does not count | The table of 21a, "VariableFact" |

The changed expected files of `rust-workspace` (a SQLite box from
`rusqlite`, the entry for `sqlx` renamed `db`), `rust-pattern-worker-event`,
`wrangler-all-kinds`, `wrangler-env-cross` and `wrangler-not-read` (the
jobs of `21c`), and the `"format": 3` of each `expected/map.json`, are
checked one by one in the review.

## Slices

Each slice ends with `cargo xtask ci` and the browser tests green, and a
commit. Test first.

| # | Slice | What a person sees after it | Risk |
| --- | --- | --- | --- |
| 1 | **The catalog.** `crates/model/catalog/targets.txt` and `packages.txt` with the first catalog of `21b`, the parser, the table and the match in `ikarita-model`; each test of `21b` "The tests". | nothing | Low: data and a pure function. The exact names: check each one on its registry while copying. |
| 2 | **The facts of the JavaScript reader.** `PackageFact` and `VariableFact` in the boundary (03a) and the checks of the core; the declared and used facts, the Prisma provider, the variables, the three entries. The core does not use them yet. Unit tests of each form. | nothing | Medium: the walk of the parse child; the speed test of 1 000 files. |
| 3 | **The facts of the Rust and Go readers.** The declared facts from `cargo metadata` with the line of the key, the extern name, the paths of `use` lines; the Go imports with the version of `go.mod`; the variables of both. | nothing | Medium: the extern name and the lines of `Cargo.toml` for an inherited dependency. |
| 4 | **The catalog join and format 3.** The parts `service:` and `database:`, the relations `package`, the facts, the two general entries; format 3 of the map data; the two groups of the band `store` (08a); the committed pages of `21d` with `## Not known from the code` for each part of the role data or outside; the examples `services-*` and `variables-forms`. | the committed map and `--json` show services and databases | Medium to high: every expected `map.json` changes once, and each data store page. |
| 5 | **The jobs.** The keys `triggers.crons` and the consumer jobs of the Wrangler reader, `RunsFact` and its join, the relation `consumes`, the JavaScript Worker handlers, `vercel.json` in the JavaScript reader, the band `job` (08a), the job pages; the examples `jobs-*`. | jobs in the committed map | Medium: the join to the handler; the entries that leave 06a. |
| 6 | **The page.** The snapshot 5 (14a); the card of `21d` (the fact words, the relation words, `Not known from the code` for the three roles); the limit of 12g at 180 000 bytes; the guide page "Read the map" with "Outside services, databases and jobs" and how to add a row of the catalog. Pictures in ink and paper at 1440 × 900 and 390 px: the first picture and the card of Stripe, PostgreSQL and the cron job of `services-catalog` and `jobs-wrangler`, and the first picture of ikarita. | the release | Low to medium: the size of the script (measure after each change). |
| 7 | **The committed map of ikarita and the README.** `ikarita map` on ikarita (the job page, the README), the README and `crates-io.md` of the repository name what is new, the speed measures of `21d` in this ticket. | the release text | Low. |

## Checks

- Each test of `21a`, `21b` and `21c` "The tests".
- The size of the style and the script after each slice of the page: at
  most 180 000 bytes (D286).
- `ikarita map` of 1 000 JavaScript files of 5 KB in at most 1 second in
  the release build, with and without the imports of the catalog; the
  first picture of `example-fleet` in less than 300 ms (D289).
- The committed map of `example-shop` and `example-fleet` changes only
  in the README entry and the data store pages (21d).

## Open questions for the owner

1. The description comments of `21d` (D287): the way for purpose, group,
   fallback and importance in `0.1.0-alpha.9`?
2. `Not known from the code` on each data store too, or only on the new
   parts (D283)?
3. One database box for each engine and repository, or for each App and
   engine (D276)?

## Result

Built in slices 1 to 7 on the branch `feat/alpha-7`; not released.

- The catalog: 58 targets (51 outside services, 7 database engines) and
  177 package rows (173 with a target).
- The new examples: `services-catalog`, `services-prisma`,
  `services-no-engine`, `variables-forms`, `jobs-wrangler` and
  `jobs-vercel`.
- The first picture of ikarita has 6 boxes: the new job
  `cron trigger ikarita-share` in the first row of the frame, with one
  line to `ikarita-share-service` (21d).
- The style and the script of the page: 169 099 bytes of 180 000 (D286),
  after shorter comments in the script (8 474 bytes less).

The speed (21d, "The speed"), on a laptop of the build (Apple silicon),
release build, `ikarita map --json --dry-run`, the median of 5 runs:

| Measure | Before (the commit of the spec) | After (slice 7) | Goal |
| --- | --- | --- | --- |
| 1 000 TypeScript files with 5 imports each | 0.16 s | 0.17 s | at most 1 s |
| 1 000 TypeScript files, each with `stripe` and `process.env.STRIPE_SECRET_KEY` | 0.13 s | 0.14 s | at most 1 s |
| The first picture of `example-fleet` (Chromium, median of 5) | — | 15.2 ms | less than 300 ms |

The services, databases and jobs are in the release `0.1.0-alpha.7`,
which is prepared and not published. It adds no crate. The style and the
script of a page are 174 466 bytes of 180 000, and the binary has
12.9 MB. A share of `0.1.0-alpha.6` holds a snapshot 4, and the test of
the older shares now locks one, so the view of `0.1.0-alpha.6` must open
it (D263).

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [What role does each part have?](/wayfinder/tickets/16-what-role-does-each-part-have.md)
