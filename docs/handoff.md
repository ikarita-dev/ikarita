---
type: Handoff
title: "Handoff — the state of 2027-01-01"
description: "The state of the work on ikarita: the published version, the last releases, the branches with work on them, what is in build, the open items and how the work is done."
tags: [ikarita, handoff]
generated: { by: "claude-code/claude-opus-5-6", at: "2027-01-01T01:44:52+09:00" }
---

# Handoff — the state of 2027-01-01

Read this first when the work resumes. Then read the
[brief](/brief.md) (the four questions), the [build map](/build/map.md)
and the newest entries of the [log](/log.md).

## 1. State

- **The series `0.1.0-alpha.63` to `0.1.0-alpha.67` is done.** The owner started the work again on 2026-12-31. His order: an open folder
  tells its part of the way for CakePHP, Rust, Go, Laravel and Python, one release for each. All five are published.
- **The next work waits for the decision of the owner:** the mockup of the ideas of issue 26 (I49, on `docs/map-mockup`), Flask (I50, the
  plan is on `docs/flask-plan`), and a short program name. Both branches wait and are not merged. No new work starts before he decides.
- **Published:** `0.1.0-alpha.67` (2027-01-01 01:43, run 52998511224), tag
  `v0.1.0-alpha.67` on `81c891b59`. Fifteen crates on crates.io, the GitHub Release with
  six files (four of them archives), the view and the site on `https://ikarita.dev`.
  The new home page is live; the owner confirmed it on 2026-12-26 (D943). The new guide is live
  since `0.1.0-alpha.41`; the owner accepted it on 2026-12-27.
- **Open:** a test of the phone layout (D1116 to D1120) on a real phone. The owner accepted it from the pictures.
- **Open:** one try of the link in the comment of a pull request (D1121 to D1124) in `ikarita-dev/bike-workshop`.
- **Open, the cause is not known:** in WebKit on Linux, the text of a file sometimes does not come
  (`read-hostile.spec.js:74`, runs 52294976821 and 52493693836). The measurement
  was green in `0.1.0-alpha.55`, `0.1.0-alpha.56` and `0.1.0-alpha.57`, 59 tries together; it stays.
- **Not published, and it never will be:** `0.1.0-alpha.56` (bcb9d29c9). Its first picture was too slow in CI: 304 ms on
  `development` (run 52543106252, attempt 1) and 328 ms on `main` (run 52567803288), and the limit is 300 ms. A red speed
  test is not run again to get a green one (D1143). `0.1.0-alpha.57` has all of it.
- **Not published, and it never will be:** `0.1.0-alpha.59` (eef5ae28a on `main`). Its page was under the limit (265 ms), but the
  control of the speed test failed (run 52658638701): 40 % more work showed as 8 % more time, so the measurement said nothing. The test
  now counts the work of the page and not its waits (D1169). `0.1.0-alpha.60` has all of it (D1170).
- **Published before it:** `0.1.0-alpha.66` (2027-01-01 00:19, run 52985779079), tag on `6f813fa1c`: the inside of a folder of a
  Laravel app, and the phone (D1186, D1188 to D1190).
- **Published before it:** `0.1.0-alpha.65` (2026-12-31 23:11, run 52971772061), tag on `7fa3ed1b7`: the inside of a package of a
  Go app (D1180 to D1185), and the repair of apps that got no map (D1187).
- **Published before it:** `0.1.0-alpha.64` (2026-12-31 20:12, run 52950438508), tag on `153f70854`: the inside of a folder of a
  Rust app (D1177 to D1179).
- **Published before it:** `0.1.0-alpha.63` (2026-12-31 16:57, run 52924239777), tag on `3266a2405`: the inside of a folder of a
  CakePHP app (D1175, D1176).
- **Published before it:** `0.1.0-alpha.62` (2026-12-31 02:34, run 52798774096), tag on `a43bcf7fb`: a click on a box in Impact, and
  the helpers in two columns (D1172 to D1174).
- **Published before it:** `0.1.0-alpha.61` (2026-12-30 19:34, run 52727026095), tag on `6a1a91034`: an address in a card is the
  link (D1171).
- **Published before it:** `0.1.0-alpha.60` (2026-12-30 17:52, run 52710191142), tag on `6e4eb0eb4`: the path of a request in Django
  ([33m](/spec/33m-request-map-python-django.md), D1154 to D1168), and the tables of SQLAlchemy and SQLModel
  ([33l](/spec/33l-request-map-python-orm.md), D1147 to D1153). Step 3b (the middleware and the templates) is not built.
- **The owner decided on 2026-12-30:** after `0.1.0-alpha.58`, `0.1.0-alpha.59`, Django in `0.1.0-alpha.60`, and a written plan for
  Flask from a study of public apps, the work stops. `0.1.0-alpha.61` is one change that he asked for after it (D1171), and
  `0.1.0-alpha.62` has one more: the two columns of helpers (D1173), which he accepted from the pictures. The other two changes of
  `0.1.0-alpha.62` are decided by the lead, and the owner has not confirmed them: the repair of Impact (D1172) and the start on a
  phone (D1174).
- **The inside of a folder for the other stacks** ([33i](/spec/33i-inside-a-folder.md)): CakePHP has it since `0.1.0-alpha.63` (D1175,
  D1176), Rust since `0.1.0-alpha.64` (D1177 to D1179), Go since `0.1.0-alpha.65` (D1180 to D1185), with the repair of apps that got no map
  (D1187), Laravel since `0.1.0-alpha.66` (D1188 to D1190), with the phone repair (D1186), and FastAPI and Django since `0.1.0-alpha.67`
  (D1191, D1192). It is the last release of the order of the owner. The lead decided D1175 to D1192, and the owner has not confirmed
  them.
- **What stays open after `0.1.0-alpha.67`:**
  - The owner evaluates the five releases, and confirms or changes D1175 to D1192.
  - He decides the next work: the mockup (I49), Flask (I50), or a short program name. Symfony and plain TypeScript have no date.
  - Step 3b of Django: the tables of the middleware, of the templates and of the packages ([33m](/spec/33m-request-map-python-django.md)).
  - The code behind GraphQL is not followed.
  - What a command, a job or a seed writes is not in the words `read` and `written`, in each stack.
  - A full folder shows no line between its rows, and a folder that uses very many others has a small picture, for example
    `saleor/graphql/order/`.
  - `Console/` of a small Laravel app is smaller with its schedules at the left, 63 % and not 89 % (D1192).
  - The smaller gaps are rows of the [initiatives](/initiatives.md) with the date 2026-12-31.
- **Before the next change of the page:** the style and the script of the page have **1 byte free** below the limit of 224 000 bytes
  (D336): the page that `open` writes to a file with the button `Share` has 223 999. So the next feature on the page must first make
  something smaller, with shorter code and never with a removed function. The files of the phone have a limit of their own, 12 000 bytes,
  and are almost full too.
- **The owner stopped new features on 2026-12-26.** On 2026-12-29 he said yes to one more: the link to the map
  in the comment of a pull request (D1121 to D1124, I42), on `feat/comment-link`. Then comes the feedback of other engineers.
- **The first real comment in a pull request** is in the public example app `ikarita-dev/bike-workshop`
  (pull request 1, open), since 2026-12-28.
- **Paused:** follow one address for Rails (I29), on `feat/rails-follow`. Its state is in
  `docs/TASKS.md` of that branch. Keep the branch.
- **The second part of the audit** (a reader answers questions with only the map) waits: the
  owner chooses the moment.
- **Not started:** the columns and the foreign keys of a table for Laravel and CakePHP
  (I14, I17).
- **Ruby, PHP and Python are complete as planned.** Ruby (issue #8, closed):
  `0.1.0-alpha.13` to `0.1.0-alpha.15`. PHP (issue #9, closed):
  `0.1.0-alpha.20` to `0.1.0-alpha.22`. Python (issue #10, closed):
  `0.1.0-alpha.23` to `0.1.0-alpha.25`.
- **Branches that stay:** `main`, `development` and
  `research/map-prototype`. The last one is kept on purpose, to compare
  the first prototype with the product; never delete it.
- **Branches with work on them:** `release/0.1.0-alpha.60` and `feat/python-django` (step 3 of Python), `release/0.1.0-alpha.59` (with `feat/python-orm`),
  `proto/own-tap` (a click of the page itself, not used), the paused branch (above),
  and the branches of the audit (below).
  The branches of `0.1.0-alpha.19` to `0.1.0-alpha.58`, for example
  `feat/description-file` and `release/0.1.0-alpha.19`, and the branches of the
  new map (`docs/request-map-spec` and `feat/request-map`) are
  merged into `development`; delete them only with the owner's yes.
- **The audit of December** runs on its own branches. Its reports are on
  `audit/2026-12-reports`. Its repairs are on `fix/fleet-size-check`
  (pull request 21, open), `fix/browser-service-ports` and
  `perf/reuse-map-lines`. Nothing of the audit is on `development` yet.
  Keep these branches.
- **CI:** the speed tests have their own test binary and run alone
  (D495); they compare work on one machine and have no limit in seconds but
  a guard against a hang (D800, D801). The flaky start of
  `wrangler dev` in the browser setup (see the log of 2026-12-21) is repaired on
  `fix/service-ports-of-the-tests` (I28), in a shorter form than on
  `fix/browser-service-ports`.

## 2. The last releases

- **`0.1.0-alpha.67`** (run 52998511224): an open folder of a FastAPI or a Django app tells its part of the way (D1191,
  [33i](/spec/33i-inside-a-folder.md)), and the schedules stand at the left of an open folder (D1192).
- **`0.1.0-alpha.66`** (run 52985779079): an open folder of a Laravel app tells its part of the way (D1188, D1190,
  [33i](/spec/33i-inside-a-folder.md)), the components of Livewire answer beside the controllers (D1189), and on a phone an open folder
  starts at its own files (D1186).
- **`0.1.0-alpha.65`** (run 52971772061): an open package of a Go app shows its files and tells its part of the way (D1180 to D1185,
  [33i](/spec/33i-inside-a-folder.md)), and an app whose values follow each other in a circle gets its map (D1187).
- **`0.1.0-alpha.64`** (run 52950438508): an open folder of a Rust app tells its part of the way (D1177 to D1179,
  [33i](/spec/33i-inside-a-folder.md)).
- **`0.1.0-alpha.63`** (run 52924239777): an open folder of a CakePHP app tells its part of the way: who asks it, what each file does,
  the tables and the services (D1175, D1176, [33i](/spec/33i-inside-a-folder.md)). Snapshot 21, map data format 10.
- **`0.1.0-alpha.62`** (run 52798774096): a click on a box in Impact opens its card again (D1172), and the helpers of a Rust, a Go or
  a Python app stand in two columns when the picture gets larger (D1173, D1174, [33c](/spec/33c-request-map-rust.md)). Snapshot 21,
  map data format 10.
- **`0.1.0-alpha.61`** (run 52727026095): an address in a card is the link (D1171,
  [12e](/spec/12e-page-card.md)). Snapshot 21, map data format 10.
- **`0.1.0-alpha.60`** (run 52710191142): the path of a request in Django
  ([33m](/spec/33m-request-map-python-django.md)). Snapshot 21, map data format 10.
- **`0.1.0-alpha.59`** (never published, D1170; all of it is in `0.1.0-alpha.60`): the tables of SQLAlchemy and SQLModel
  ([33l](/spec/33l-request-map-python-orm.md)). Snapshot 21, map data format 10.
- **`0.1.0-alpha.58`** (run 52644108381): the path of a request in a FastAPI app with SQL text
  ([33k](/spec/33k-request-map-python.md)). Snapshot 21, map data format 10.
- **`0.1.0-alpha.57`** (run 52617961072): a word for routes and tables that are missing, the menu of the site on a
  phone, and a faster first picture ([39d](/spec/39d-nothing-silent.md)). Snapshot 21, map data format 10.
- **`0.1.0-alpha.56`** (never published, D1143; all of it is in `0.1.0-alpha.57`): the first page of a map has the limits of its own apps, and a test
  proves the table of the frameworks ([39b](/spec/39b-your-stack.md)). Snapshot 21, map data format 10.
- **`0.1.0-alpha.55`** (run 52537857890): the site has its Docs, and its pictures show the page of today
  ([39a](/spec/39a-two-doors.md)). Snapshot 21, map data format 10.
- **`0.1.0-alpha.54`** (run 52508709919): a link to the map in the comment of a pull request
  ([37a](/spec/37a-pull-request-comment.md)), and the change stands out ([38a](/spec/38a-only-the-change.md)). Snapshot
  21, map data format 10.
- **`0.1.0-alpha.53`** (run 52467153911): a layout for a phone and a narrow window (D1116 to D1120,
  [12h](/spec/12h-page-narrow.md)), and the button of a folder leads to the folder (D1115,
  [12e](/spec/12e-page-card.md)). Snapshot 21, map data format 10.
- **`0.1.0-alpha.52`** (run 52415156729): each name of a file or a folder in a card opens (D1113), and a
  mark keeps its width (D1114, [12e](/spec/12e-page-card.md), [12c](/spec/12c-page-views.md)). Snapshot 21, map
  data format 10.
- **`0.1.0-alpha.51`** (run 52370906445): a click on a place of a card opens the file, and a file of a
  shared map opens on GitHub (D1111, [34a](/spec/34a-read-files.md)). Snapshot 21, map data format 10.
- **`0.1.0-alpha.50`** (run 52330034506): Next.js and React files that the parser refused (D1109, D1110,
  [19a](/spec/19a-js-reader.md)), and the description of a part, which the card hid since `0.1.0-alpha.48`
  (D1112, [12e](/spec/12e-page-card.md)). Snapshot 21, map data format 10.
- **`0.1.0-alpha.49`** (run 52270808246): up to 8 parse children, the kept replies, one read of the
  committed map, the map for the next `open`, and the signature of the kept files (D1090 to D1092, D1100, D1101,
  D1103 to D1107, [03e](/spec/03e-command-runner.md), [13a](/spec/13a-compared-point.md)), the `.gitignore` of the
  map folder (D1108, [09a](/spec/09a-committed-map.md)), and the number of pages in a box. Snapshot 21, map data
  format 10.
- **`0.1.0-alpha.48`** (run 52245646334): the first picture of a repository with several programs
  (D1089, D1098, [33j](/spec/33j-repository-picture.md)), and an open folder that tells the flow in Next.js
  and Rails apps (D1086 to D1088, D1097, [33i](/spec/33i-inside-a-folder.md)). Snapshot 21 (D1096), map data
  format 10.
- **`0.1.0-alpha.47`** (run 52158995826): the card folds to one line (D1076,
  [12e](/spec/12e-page-card.md)), the card of a page has the button `Follow <URL>` (D1077,
  [35a](/spec/35a-follow-one-address.md)), and the legend has a button `Close` (D1075,
  [12c](/spec/12c-page-views.md)). Snapshot 20, map data format 10.
- **`0.1.0-alpha.46`** (run 52137885128): `ikarita comment` prints what a change does and the URLs
  to check, and `ikarita comment --on` writes the CI job file that keeps it in each pull request on
  GitHub (D1040 to D1057, [37a](/spec/37a-pull-request-comment.md),
  [37b](/spec/37b-comment-command.md)). The map has the routes of `.route_with_tsr`. Snapshot 20, map data
  format 10. No comment was written on GitHub yet, and the link to a map in the comment waits for the
  owner. The owner has not confirmed the decisions of the lead.
- **`0.1.0-alpha.45`** (run 52094575542): a request starts at the main file of the routes, each
  place has the number of its own URLs, the plugins have an arrow of their own, and a number says
  when more routes are not read (D1070 to D1074, [33b](/spec/33b-request-map-work.md)). Snapshot 20,
  map data format 10; the picture of a request has a new optional key `others`. The owner has not
  confirmed the decisions of the lead.
- **`0.1.0-alpha.44`** (run 52070254680): a Livewire component of a Laravel app has its
  addresses to check, and a route of a component has its page (D1060 to D1063,
  [33b](/spec/33b-request-map-work.md)). The PHP code in a Blade file is not read. Snapshot 20, map
  data format 10. The owner has not confirmed the decisions of the lead.
- **`0.1.0-alpha.43`** (run 52031838111): the map that an agent opens has the list of the commits
  (I33, D1021, [23c](/spec/23c-open-for-an-agent.md)): the local server continues after the command and
  stops by itself. The local server gives the map only at an address with a secret (D1022). Snapshot 20,
  map data format 10. The owner has not confirmed the decisions of the lead.
- **`0.1.0-alpha.42`** (run 52014688796): repairs for Rails
  ([33h](/spec/33h-request-map-rails-addresses.md)). A callback that a controller skips is not on its
  addresses (D1030): older versions could show a sign-in check on an open address. An action that
  always gives data shows no page (D1031). Snapshot 20, map data format 10. The owner has not
  confirmed the decisions of the lead.
- **`0.1.0-alpha.41`** (run 51986524706): each router of a Rust app keeps its own prefix
  (I30, D1018, [33d](/spec/33d-request-map-rust-work.md)), and an address says when the map does not
  know its start (D1019, [35a](/spec/35a-follow-one-address.md)). A route behind `if T::CONSTANT`
  still shows for each type. Snapshot 20, map data format 10. The owner has not confirmed the
  decisions of the lead.
- **`0.1.0-alpha.40`** (run 51971298279): the Rust reader reads each `Cargo.toml`
  itself and runs no `cargo` (I26, D986, [04a](/spec/04a-rust-reader.md)). One broken `Cargo.toml`,
  `go.mod` or Wrangler file takes only its own parts from the map, and the terminal and the page
  name it (D1010 to D1013). The order of the members of a workspace changes nothing (I27, D1014).
  Snapshot 20, map data format 10. The owner has not confirmed the decisions of the lead.
- **`0.1.0-alpha.39`** (run 51959299232): follow one address for
  Next.js (I21, [35c](/spec/35c-follow-one-address-nextjs.md), D990 to D1000), with the
  actions, the sign-in library and the gaps. Snapshot 20, map data format 10. Tables in SQL
  text, Supabase, tRPC and the packages of the repository come later. The owner has not
  confirmed the decisions of the lead.
- **`0.1.0-alpha.38`** (run 51932717692): the page of `ikarita open` in a
  terminal shows before the ages of the descriptions are ready (I18, D974,
  [13b](/spec/13b-description-age.md)). `Share` waits for all of them.
  The folder of the helpers of a Next.js app is open when it hides a way from the sign-in to a
  service (I20, D977, D978, [33g](/spec/33g-request-map-nextjs.md)), with two repairs of the
  picture (D975, D976) and two of the marks (D987, D988). A file that ikarita cannot read removes no description (I25, D985,
  [29a](/spec/29a-description-file.md)). The owner accepted the form of D977 and has not confirmed the other
  decisions. Map data format 10, snapshot 19.
- **`0.1.0-alpha.37`** (run 51903586168): the card of a table says first what the
  table is for (D972), and has its columns with the button `Copy query` (D969) and the
  tables that a foreign key joins with it (D973,
  [36b](/spec/36b-address-before-after.md)). The columns and the foreign keys are for Rust
  with SQL only. A map of a commit does not copy pictures, fonts and other media (I16, D971,
  [13a](/spec/13a-compared-point.md)). ikarita never connects to a database. Map data format 10, snapshot 19. No
  new crate. The owner asked for the columns and has not confirmed the decisions of the
  lead.
- **`0.1.0-alpha.36`** (run 51898786515): the addresses to check for Rails
  ([33h](/spec/33h-request-map-rails-addresses.md), D950 to D955, D957, D958), and one
  closed row for the approximate addresses, for each framework (D956). It repairs the
  routes in `with_options` (D953), the files `test_<x>.rb` in `app/` (D954) and a stop with
  no message (D951). Map data format 10, snapshot 19 (D959). No new crate. The way of one
  address and "Different now" are not there for Rails. The owner has not confirmed the
  decisions of the lead.
- **`0.1.0-alpha.35`** (run 51886298637): what an address does now that it did
  not do before, and the place that makes a table
  ([36b](/spec/36b-address-before-after.md), D960 to D968), for Rust with Axum, Laravel
  and CakePHP; the commit of the map that `ikarita map` suggests
  ([10b](/spec/10b-commands-map-check.md), D970). Only the local server gives the
  differences and the places. Map data format 10, snapshot 18. No new crate. The owner
  accepted the form (D960); the owner has not confirmed the decisions of the lead.
- **`0.1.0-alpha.34`** (run 51876373905): the path of a request and the
  addresses to check for Next.js ([33g](/spec/33g-request-map-nextjs.md), D910 to D924);
  the new home page with two bike workshops ([14e](/spec/14e-shared-page.md), D925 to
  D929); the way to a change through an open folder (D942). The style and the script
  have at most 216 000 bytes (D941). The home page has the three changes that the owner
  asked for (D943). Map data format 10, snapshot 18 (D940). No new
  crate. The owner accepted the form of the picture and the home page; the owner has not
  confirmed the other decisions of the lead.
- **`0.1.0-alpha.33`** (run 51852969635): where and why the code changed
  ([36a](/spec/36a-where-and-why.md), D930 to D939): the view Change of the local
  page lists the commits with the reason from their messages, and one change shows
  only its places. The messages are in no shared map. The block of `AGENTS.md` has a
  new rule 4. The style and the script have at most 211 500 bytes (D937). Map data
  format 9, snapshot 17. No new crate. The owner accepted the form (D930); the owner
  has not confirmed the decisions of the lead.
- **`0.1.0-alpha.32`** (run 51840106662): the way of one address for Rust
  with Axum ([35b](/spec/35b-follow-one-address-rust.md), D900 to D905); the App in
  the root folder is the first picture when it answers most of the addresses (D909);
  the first picture of the page shows sooner (12g). The style and the script have at
  most 209 000 bytes (D906). Map data format 9, snapshot 17. No new crate. The owner
  has not confirmed the decisions of the lead.
- **`0.1.0-alpha.31`** (run 51810857086): the path of a request for Rails
  ([33f](/spec/33f-request-map-rails.md)); the names of the tables and the words of
  the services for CakePHP and Laravel (D894); the line of the file that chooses a
  database (D896); two forms of new Ruby (D895); the page of the local server
  comes sooner (29c); a box for each service and store of the App (D898), and the
  first picture of an App with its own engine (D899); only changed files give
  addresses to check (D924). Map data format 9, snapshot 16.
  No new crate. The owner has not confirmed the decisions of the lead, but D888.
- **`0.1.0-alpha.30`** (run 51802895703): the path of a request and the
  addresses to check for Rust with Axum ([33c](/spec/33c-request-map-rust.md)) and
  for Go with net/http, chi, Gin, Echo and gorilla/mux
  ([33e](/spec/33e-request-map-go.md)); each address on a card follows its way,
  with a field that finds it, and the green mark of the routes (D890 to D892).
  The style and the script have at most 204 000 bytes (D893). Map data format 9,
  snapshot 15. No new crate. The owner has not confirmed the decisions of the
  lead.
- **`0.1.0-alpha.29`** (run 51747034206): the way of one address, for
  CakePHP and Laravel ([35a](/spec/35a-follow-one-address.md), D850 to D857), a
  picture of the impact that a person can read in a full folder (12b, 12c, D840
  to D843), the map of a Go app with a missing or an old `go` (D858, D859), and
  the facts of the Rust reader ([33d](/spec/33d-request-map-rust-work.md)): the
  complete addresses of Axum, and the frame of `src/` (D839). Map data format 9,
  snapshot 14. No new crate. The owner confirmed D854, decided D857, and
  accepted the form of the two features from their pictures; the other
  decisions are not confirmed one by one.
- **`0.1.0-alpha.28`** (run 51693389937): the text of a file in the map
  ([34a](/spec/34a-read-files.md), D810 to D815), and release C of the new map:
  the addresses to check after a change of a file, for CakePHP and Laravel
  ([33a](/spec/33a-request-map.md), D785 to D794). The view Change hides no
  change. Map data format 9, snapshot 13. No new crate. The owner has not
  confirmed D785 to D794 and D810 to D815.
- **`0.1.0-alpha.27`** (run 51612677493): the releases A and B of the new map
  ([33a](/spec/33a-request-map.md), [33b](/spec/33b-request-map-work.md)). The
  list "Parts" is the file list of the repository as GitHub shows it (D740 to
  D758), each top folder has a box (D759), and the first picture of a CakePHP
  or a Laravel app follows a request (D770 to D784). A shared map names no file
  that is in no commit (D757, D780): from `0.1.0-alpha.18` to `0.1.0-alpha.26`
  the content folders and the static folders did. The Python reader is faster
  (32e). Map data format 9, snapshot 12. No new crate. The owner has not
  confirmed D747, D751 to D758 and D770 to D784.
- **`0.1.0-alpha.26`** (run 51578594693): release B of the content folders and the static folders
  ([28a](/spec/28a-content-and-static-folders.md), D713 to D719): the folders
  that Go and Rust code reads, embeds and serves, and the assets folder of a
  Wrangler file; and the routes of CakePHP with `:controller` and `:action`
  ([31e](/spec/31e-php-routes-views.md), D730 to D736). In Tatoeba, 190 of
  190 public actions have a route (177 before). No new crate. The owner has
  not confirmed D713 to D719 and D730 to D736. An update of
  the tool does not make a text old when the code did not change (D760,
  [29a](/spec/29a-description-file.md); not confirmed by the owner).
- **`0.1.0-alpha.25`** (run 51527679141): release C of the Python reader
  ([32g](/spec/32g-python-jobs-addresses.md)), the last one: the schedules of
  Celery beat, APScheduler and Airflow, the services by address, the content
  folders and model files, the notebooks, and the dashed line from a website
  to the app beside it that answers, in each language (D708). With Rust, the
  site shows `cargo install` first (D711). No new crate. Issue #10 is
  closed.
- **`0.1.0-alpha.24`** (run 51515937672): release B of the Python reader
  ([32f](/spec/32f-python-routes-commands.md)): the routes of Django and its
  REST framework, FastAPI and Flask, the templates, the commands and the
  tools of an MCP server. The map finds all 855 routes of open-webui, all
  179 of healthchecks and all 98 tools of mcp-atlassian. A badge is never
  cut (D677). No new crate.
- **`0.1.0-alpha.23`** (run 51509075709): release A of the Python reader
  ([32a](/spec/32a-python-reader.md) to
  [32e](/spec/32e-python-examples.md)): the Django, FastAPI and Flask apps,
  packages and scripts, their imports, descriptions, services, database
  engine and static folders; and the install by an agent
  ([30b](/spec/30b-agent-install.md)): the line to paste, `setup.md` and the
  sitemap. It added the fifteenth crate, `ikarita-reader-python`.
- **`0.1.0-alpha.22`** (run 51487132155): release C of the PHP reader
  ([31f](/spec/31f-php-jobs-addresses.md), D580 to D584 and D656 to D659):
  the schedules of Laravel and Symfony, the services by address, the
  content folders and the calls of the JavaScript. A Rails route with a part
  that is not fixed shows with `…`. No new crate. Issue #9 is
  closed.
- **`0.1.0-alpha.21`** (run 51471196311): release B of the PHP reader
  ([31e](/spec/31e-php-routes-views.md)): the routes of Laravel, Symfony
  and CakePHP, the views and the commands. BookStack, wallabag and Passbolt
  publish their API routes, and the map finds all 154.
- **`0.1.0-alpha.20`** (run 51458292181): release A of the PHP reader
  ([31a](/spec/31a-php-reader.md) to [31d](/spec/31d-php-examples.md)): the
  apps, their parts, the class lines, the services, the database engine and
  the static folder. It added the fourteenth crate, `ikarita-reader-php`.
- **`0.1.0-alpha.19`** (run 51378677051): the descriptions outside the code
  ([29a](/spec/29a-description-file.md) to
  [29c](/spec/29c-description-file-page.md)).

The map data is format 10 and the snapshot is version 19 (D959). A share of
an older version opens with the view of its version (D84). The records are
in [ticket 21](/build/tickets/21-release.md). The owner gave the lead the
open decisions and the publication of each finished release until release C
of the Python reader was published, and then for `0.1.0-alpha.27`. This ended
with `0.1.0-alpha.27`. On 2026-12-25 the owner asked the lead to keep improving
and to document each initiative: see the [initiatives](/initiatives.md). There is no Windows and no
Homebrew yet.

## 3. Next: each piece that makes the app

The owner's rule (2026-12-20): **the map shows each piece that makes the
running app, not only its code.** It leaves out what does not run in the
app and what a person does not need to understand it.

The plan of the owner of 2026-12-23 (PHP, then Python) is built. Next:

1. **The way of one address for Go** (I4 of the
   [initiatives](/initiatives.md)); Rust has it in `0.1.0-alpha.32`.
2. **The other frameworks** ([33b](/spec/33b-request-map-work.md), "The
   releases"): Django, Symfony, FastAPI and Flask, then Next.js, Astro,
   SvelteKit and Nuxt.
3. **A command `ikarita uninstall`** (section 4). It needs a spec first.

## 4. Other open items

- **A command `ikarita uninstall`** (the owner, 2026-12-23): the steps by hand are too many. It needs a spec first. It
  removes from the computer the binary (of the install script or of
  cargo), the skill in `~/.claude/skills/ikarita` and
  `~/.agents/skills/ikarita`, the cache, and the record of the shares.
  The record holds what deletes a link early, so the command asks before
  it goes. It removes from a repository the hooks, the merge driver, the
  CI file, the block of `AGENTS.md` and `docs/ikarita/`.
- **Open issues:** #11 (a copied third-party library in a static folder is
  shown as a website), #17 (no line for a call to an address held in a
  configuration variable), #18 (keep the facts that the readers read and
  drop today), #19 (test the component files on real Vue, Nuxt and Svelte
  repositories), #20 (polish the grid of dots; it waits for the end of the
  holidays).
- **Sizes:** the data and the HTML of the page `example-fleet` are 283 928 of
  285 000 bytes. The page script and style in mode `local` are 196 359 of
  200 000 bytes, with no comments (D785, D880). The page of one very large app is 11.8 MB.
- **An idea, not built:** a speed test that compares 500 and 1 000 files on one
  machine, so that it finds a slower tool and not a slower machine.
- **A share of the button `Share`** has no list: when its message is closed, a
  person cannot delete it early (14c).
- **Edit in the map when an agent opened it.** An agent runs `ikarita open`
  with no terminal, or with `--json`, so there is no local server, and the
  card has no `Edit` (23b, 29c). The person must run `ikarita open` in a
  terminal.
- **`useSWR` is no request name of JavaScript** (22a). In khoj, 11 calls of
  the website have no line for this reason (32g).
- **The head of a frame cuts a long name.**
- **Homebrew and Windows:** there is no formula and no version for Windows
  yet.
- **The branches of the audit** (section 1) wait for a review.
- **Known points of the map from the Ruby tests:** dense model folders,
  a long list of entry points on the card of a Rails app, no phone layout
  of the map.
- **Dense pictures of a large folder**, in each language. The PHP tests
  show it best: in a public Laravel app, `app/Models` has 109 files and
  1 061 lines, and `app/` has 19 folders and 97 lines. The lines are right,
  but the picture is hard to read. Two ideas: in the impact view, draw only
  the parts that relate to the chosen part; in the structure view, fold what
  has no line to the rest, or start from the list for a large folder. This
  is work on the view, not on a reader.
- **D331** (the zoom stays when the card opens): the owner asked for an
  explanation; it is still owed.
- **`cargo package` warns** "ignoring test … not included in the
  published package" for each of the nine test binaries. This is
  expected: the package leaves the tests out on purpose. It does not fail
  CI.

## 5. How the work is done

- The owner decides; the lead (an agent) plans, reviews and reports, and
  writes no product code; workers (agents) write the code on a branch
  `feat/…`, `fix/…` or `docs/…` from `development`.
- Each new rule is a row in [decisions](/decisions.md); a row that the
  lead decided alone says so until the owner confirms it.
- Pictures for the owner use the ink theme only.
- Before a commit or a merge, the binary of the branch comes first in
  `PATH` in the same command, so the hooks write the map with the code of
  the branch.
- Releases are small, one by one. No push of `main`, no tag and no
  release without the owner's yes. The owner approves the environment
  `release` in GitHub (two times for each release).
- Merged branches are deleted only with the owner's yes; `main` and
  `development` are never deleted.
