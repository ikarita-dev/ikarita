---
type: Spec
title: "ikarita spec — services, databases and jobs on the card, the pictures and the pages"
description: "What 0.1.0-alpha.7 shows of a service, a database and a job: the exact words of the card and its section of what is not known, the place of the boxes in the folder map, the lines, the committed pages and what changes in the committed map of a repository, the map data format 3 and the snapshot 5, the size of the style and the script, the speed, what the owner asked for that this release does not give with the proposal of the lead, and what waits for 0.1.0-alpha.8. The last of four files on 0.1.0-alpha.7."
tags: [ikarita, spec, alpha-7]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-25T20:14:42+09:00" }
---

This file is the last of four files on `0.1.0-alpha.7`. [21a](/spec/21a-services-databases.md)
and [21c](/spec/21c-jobs.md) say which parts, relations and facts the map
data gets. This file says how a person sees them.

# The card

The card of a service, a database and a job has the sections of 12e for a
part that is not code, in this order: the head, `Facts`, **`Not known
from the code`** (new), `Uses`, `Used by`, `Code`. From `0.1.0-alpha.8`
the card of a service and a database has `Used for` after the head
(D322, `22d`). It shows only what the
code proves, and it says openly what the code does not prove (D283).

## The head

The label (`Stripe`), then the kind line: the sign of the role (D216) and
the word (`payment service`). A database has no sign: its cylinder and
its word say the role.

## Facts

The words of the new facts (the page and the committed map use the same
words; 12e, "Facts"):

| `name` | Word | Example of a line |
| --- | --- | --- |
| `package` | `package` | `package stripe ^14.2.0 in web/package.json` |
| `schema` | `engine set in` | `engine set in prisma/schema.prisma`, `engine set in config/database.yml:3` (D608, D896) |
| `default-of` | `engine by default (the environment can change it)` | `engine by default (the environment can change it) config/database.php:19` (31c, D573, D896) |
| `variable` | `variable that these files read` | `variable that these files read STRIPE_SECRET_KEY` |
| `variable-by-name` | `variable with its name` | `variable with its name STRIPE_WEBHOOK_SECRET` |
| `schedule` | `schedule (UTC)` | `schedule (UTC) 17 3 * * *` |
| `queue` | `queue` | `queue shop-orders` |
| `route` | `route` | `route /api/cron/daily` |
| `vercel-file` | `vercel.json` | `vercel.json apps/web/vercel.json` |
| `local-schedule` | `schedule` | `schedule every day at 3am` |
| `class` | `class` | `class RefreshPricesJob` |
| `command` | `command` | `command runner "Report.daily"` |
| `schedule-file` | `schedule file` | `schedule file config/recurring.yml` |

A Ruby schedule (27e) runs in the time zone of the app, so the Ruby
reader gives the fact `local-schedule`, with the word `schedule` and no
`(UTC)` (D478).

The value is in the code style, as each fact (12e). The facts `environment`,
`worker` and `wrangler-file` keep their words (02a).

## Not known from the code

The heading is `Not known from the code`. Each line is 12.5px, `--soft`,
with a `–` before it. The lines are fixed texts of the page for each role;
the map data does not hold them.

**An outside service:**

- `Whether a key of this service is set in production. The map reads the names of variables, never their values.`
- `Why the app needs this service, beyond what the descriptions of its users say.` (D324; before `0.1.0-alpha.8`: `What the app uses this service for.`)
- `What the app does when this service fails or has no key, and which other service can do the same job.`
- `How important this service is for the people who use the app.`

**Data** (a database, and also a data store of a Wrangler file):

- `Where the data is kept in production, and whether these parts use one place or several.`
- `What data it keeps, beyond what the descriptions of its users say.` (D324)
- `What the app does when it is not available.`
- `How important it is for the people who use the app.`

**A job:**

- `Whether this schedule runs in production. A deploy can change it.`
- `Why the app needs this job, beyond what the description of the part that it runs says.` (D324)
- `What happens when the job fails.`
- `How important it is for the people who use the app.`

The section is also on the card of a data store of a Wrangler file,
because the same is true for it: one rule for each role (D204). This adds
the section to the committed page of each data store (below). This is a
real doubt of D283: the owner may want the section only on the new parts.

## Uses, Used by

The rows of 12e. The words of the new facts of a relation (12e, the table
of `fact`; 09b has the same words):

| `fact` | Words |
| --- | --- |
| `package` | ``package `<name>` ``, for example ``package `@stripe/stripe-js` `` |
| `consumes` | ``takes messages from `<name>` `` |
| `runs` | ``runs `<name>` ``, for example ``runs `scheduled` ``, ``runs `/api/cron/daily` `` |

So the card of Stripe says, under `Used by`:

```text
── js-app web
   exact: package `stripe`, package `@stripe/stripe-js`
   web/package.json:14
   web/src/pay/checkout.ts:3
```

and the card of the file `checkout.ts` says, under `Uses`:
`payment service Stripe`, `exact: package `stripe``. Each place is a link
to the code (12e).

## Code

The place of `code` (21a, 21c): the first manifest line of a service or a
database, the `crons` line of a cron trigger. Then `Stable name:
service:stripe`.

# The pictures

## Where the boxes are

The folder map of `0.1.0-alpha.6` (20a, 20b) does not change its form.
The new parts are parts of level 1 with a role that is not code, as the
data stores (20a, step 5). So they are always on the first picture, in
no folder (D284):

| Picture | A job | A service, a database |
| --- | --- | --- |
| The first picture | inside the frame, in the new band `job`: the first rows of the frame, above the code | inside the frame, in the band `store`: the last rows; first the data (data stores and databases), then the outside services |
| A folder, an App, a part inside an App | an outside box above the frame (`uses-level`), when it runs a part of the picture | an outside box below the frame (`used-by-level`), when a part of the picture uses it |

**The band `job`** (a change of 08a, "The order of the rows"): a new
group 2b, after the box of the open part and before the code parts of
rank top: the boxes of the band `job`, sorted by part. The band `store`
becomes two groups: the boxes with the role `data`, then the boxes with
the role `outside`, each sorted by part. Reason: a job uses the code, and
a part is above the parts that it uses (D92); the data and the services
are used, so they are in the last rows. A picture with no job and no
service keeps its rows: no `expected/places.json` of today changes for
this rule.

## The lines

Only exact relations give lines, as today (D48): `package`, `consumes`
and `runs` are exact. The lines follow 07b and 08b with no new rule: one
line for each pair of boxes, its arrow towards the part that is used. On
the first picture of a repository whose Apps are in `crates/`, the
service has one line from the box `crates/`.

## The first picture of ikarita

From 5 to 6 boxes: the new job `cron trigger ikarita-share` in the first
row of the frame, with one line to `ikarita-share-service`. ikarita has no
package of the catalog, so no service and no database.

# The committed map

The committed map changes on purpose: it is the goal of this release
(D285). The README of the repository says so.

## The pages

| Part | Page (09a, D218) | Example |
| --- | --- | --- |
| Service | `outside-service/service-` E(id) `.md` | `outside-service/service-stripe.md` |
| Database | `data-store/database-` E(id) `.md` | `data-store/database-postgresql.md` |
| Cron trigger, queue consumer | `job/` kind `-` E(label) [`@` F(qualifier)] `.md` | `job/cron-trigger-ikarita-share.md` |
| Vercel cron job | the same | `job/vercel-cron-~2fapi~2fcron~2fdaily.md` |

- The key of `service:` and `database:` is the catalog id, not the
  label, so 09a gets one more row: for these two kinds the page name is
  kind `-` E(key). Reason: the label has capitals and spaces (`Google
  Cloud Storage`), the id does not.
- A page has the items of 09c for a part that is not code: the heading and
  `- Kind:`, `- Role: outside service` or `- Role: job` (a database has no
  `Role` line, as a data store), `- Code:`; `## What it does` with one line
  for each fact (09c, "A data store"); then **`## Not known from the code`**
  with the four lines of its role as a list; then `## Uses` and
  `## Used by` with the words above, and `## Neighbours`.
- The page of each part that uses a service or a database, or that a job
  runs, gets the line in `## Uses` or `## Used by`, as for a data store.

## What changes in the committed map of a repository

At the first `ikarita map` with `0.1.0-alpha.7`:

| Repository | Change |
| --- | --- |
| Each repository | The README: the general entry `external services and databases outside Cloudflare` becomes the two entries of 21a. |
| With a Wrangler file | Each data store page gets `## Not known from the code`. The entries `cron triggers` and `relations between a Worker and the queue that it consumes` leave the README. A Worker with crons or consumers gets its job pages and lines. |
| With a JavaScript Worker | Its `main` file gets the entry points `fetch` (and `scheduled`, `queue`, `email`) of 21c. |
| With a package of the catalog | One page for each service and database, the rows of level 1 in the README, and the `Uses` lines of the parts that use them. |
| With a `vercel.json` with crons | One page for each route. |

For ikarita itself: the README (the general entry, no entry `cron
triggers`, one more box in the first row), the new page
`job/cron-trigger-ikarita-share.md`, the line in `## Used by` of
`crate/ikarita-share-service.md`, and the new section of
`data-store/r2-ikarita-shares.md`.

# The data

- **The map data is format 3** (02c): `package`, `consumes` and `runs`
  are new values of the closed list of facts of a relation (02b), and the
  facts `package`, `schema`, `variable`, `variable-by-name`, `schedule`,
  `queue`, `route` and `vercel-file` are new names. The new kinds
  (`service`, `database`, `cron-trigger`, `queue-consumer`,
  `vercel-cron`) do not change the format by themselves (02c).
  `PackageFact`, `VariableFact` and `RunsFact` are facts of the readers,
  not keys of the map data.
- **The snapshot is version 5** (14a): it holds the map data of format 3,
  and the page reads the new words. The view of `0.1.0-alpha.7` refuses a
  snapshot 4; a shared link of an older version keeps its own view (D84).
- Each `expected/map.json` of the examples changes once (`"format": 3`,
  and the general entries); the committed map of each example and of
  ikarita changes as the table above says.

# The size of the style and the script

The style and the script are 175 978 bytes of the limit of 176 000 (D262,
D271): 22 bytes free. The new work in the page:

| Item | Bytes, estimate |
| --- | --- |
| `Not known from the code`: the section and the 12 fixed lines | 1 500 |
| The words of 8 facts and 3 relation facts | 450 |
| The style of the section | 150 |
| The order of the band `job` | 0: the core makes the places (D91) |
| The shapes and the signs of an outside service and a job | 0: the page has them since D216 |
| **Total** | about 2 100 |

**Dead code first** (D262): a scan of the page on 2026-12-18 found no
class of the style that no script uses (the two candidates, `view-change`
and `view-impact`, are made from `view-${view.view}`), and no function or
constant that only its own definition names. The view of a version reads
only its own snapshot version, so no code for an older snapshot is left.
The build looks again, with the line counts of each file, before it adds
code; it never minifies and keeps the comments (D162).

**The new limit is 180 000 bytes** (D286), the most that D259 allows,
with about 1 900 bytes left after the estimate. When a slice needs more,
the build stops and the lead decides between a cut and a decision of the
owner.

Since `0.1.0-alpha.9` the limit of 180 000 bytes applies to the style and
the script of each delivery of the view, and each delivery holds only the
script files that it can run (D335, D336); the page limit of
`example-fleet` counts only the data and the HTML (D338). See
[12g](/spec/12g-page-grounds-tests.md), "The size and the speed".

# The speed

The goals of today stay (12g, 19a): `ikarita map` of 1 000 JavaScript
files of 5 KB in at most 1 second in the release build; the first picture
of `example-fleet` in less than 300 ms; `ikarita map --dry-run` on
`example-fleet` in less than 5 seconds (D289).

- The readers already walk each node of each file that they parse (the
  imports, the paths, the binding names). A variable and a package of the
  catalog are one more test in that walk, with no new parse and no new
  file, except the Prisma schemas and `vercel.json`, which are small.
- The catalog is parsed once (about 200 rows), into a map by ecosystem
  and package. A module name tries at most one key for each `/` in it.
- The catalog join and the job join are linear in their facts.
- A new test: 1 000 JavaScript files, each with an import of `stripe` and
  a read of `process.env.STRIPE_SECRET_KEY`, in the time of the test of
  19e. The build measures the release time of both tests of 1 000 files
  before and after, and writes the numbers in ticket 25.

# What the owner asked for, and what this release does not give

The owner asked for this information on each outside service (17 Dec
2026): the services grouped by what the user does (sign-in, saving an
item); one plain sentence for each service; a key or not; optional or
necessary, and when; the fallback; which services matter for daily use;
and what is not known, said openly.

`0.1.0-alpha.7` gives only what the code proves (D283):

| The wish | In `0.1.0-alpha.7` |
| --- | --- |
| The service, its kind | yes, from the catalog |
| Where the code uses it | yes: the parts and files, with their lines |
| A key or not | in part: the names of the variables that these files read, never whether a key is set |
| What is not known | yes: the section `Not known from the code` |
| Groups by user action | no |
| One sentence of purpose | no |
| Optional or necessary, the fallback | no |
| Which services matter | no |

Code alone does not hold the purpose, the group, the fallback and the
importance: they are decisions of the people who build the app.

## The proposal of the lead for a later release (an open question)

**Description comments, written by an agent with the skill, reviewed by a
person** (D287). A comment next to the code that creates the client of a
service holds the knowledge, in a fixed form:

```ts
// ikarita: Stripe
// purpose: Takes the payment of an order.
// group: Checkout
// fallback: None. The order stays unpaid.
// importance: necessary
```

- The skill of ikarita (15) asks the agent to write or update such a
  comment when it adds or changes the use of a service; a person reviews
  it in the pull request, as each line of code.
- The reader takes the comment as a fact of the code, as a doc comment
  (D52). So the text reaches the committed map only through the code,
  as D54 requires, and the change view shows when it is older than the
  code (D53).
- The card then shows `purpose`, `group`, `fallback` and `importance`,
  and the first picture can group the services by `group`.

The open question for the owner: **is this the way you want, for
`0.1.0-alpha.9`, or do you prefer another source** (a file
`ikarita.toml` with one section for each service; or nothing more than
the section `Not known from the code`)? The lead recommends the comments,
because they stay next to the code that they describe and they need no
second file to keep current.

# What waits for `0.1.0-alpha.8`

The spec of `0.1.0-alpha.8` is [22a](/spec/22a-addresses.md) to
[22d](/spec/22d-addresses-view.md) (D300).

Out of scope of `0.1.0-alpha.7` (D213, D288):

- a service found only by an address in the code (`fetch("https://api.…")`,
  a URL in a constant): the services of a Rust Worker that calls each
  service with `fetch` are found only then;
- the line from a website to the API that it calls;
- the pages and the routes of frameworks (Next.js, Express, Astro), and so
  the line from a Vercel cron to the file of its route.

Also not in `0.1.0-alpha.7`, with no release named: the engine from
`sqlc.yaml`, `drizzle.config.ts`, a Kysely dialect or a Compose file; a
timer in the code on the card of its part (D206); the variables on the card
of a code part; a job of GitHub Actions (never: it is CI).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D48, D92 | The pictures |
| D52, D53, D54 | The proposal of the lead |
| D84 | The data |
| D91 | The size of the style and the script |
| D162, D259, D262 | The size of the style and the script |
| D204, D216 | The card |
| D283 | The card; What the owner asked for |
| D284 | The pictures; The committed map |
| D285 | The committed map; The data |
| D286 | The size of the style and the script |
| D287 | The proposal of the lead |
| D288 | What waits for `0.1.0-alpha.8` |
| D289 | The speed |

# Related

- [Outside services and databases from known packages](/spec/21a-services-databases.md)
- [The catalog of known packages](/spec/21b-catalog.md)
- [The jobs](/spec/21c-jobs.md)
- [The interactive page: the card](/spec/12e-page-card.md)
- [The places: boxes and rows](/spec/08a-places-rows.md)
- [The committed map: pages](/spec/09c-committed-map-pages.md)
- [The folder map](/spec/20a-folder-map.md)
- [Sharing: the snapshot and the link](/spec/14a-sharing.md)
- [Services and jobs (build ticket)](/build/tickets/25-services-and-jobs.md)
