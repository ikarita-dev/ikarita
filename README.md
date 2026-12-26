---
type: Readme
title: ikarita
description: "ikarita: the map of your code. A CLI tool that writes an always-current map of the Rust, Go, TypeScript, JavaScript, Ruby, PHP and Python code of one repository into the repository, and checks in CI that the map is current. Alpha."
tags: [ikarita, readme]
---

# ikarita

Maintained by adusingi. AI tools wrote much of the code.

**ikarita: the map of your code.** "Ikarita" is the Kinyarwanda word for
"map".

Agents write code faster than a person can read it. ikarita is a CLI tool.
It reads the Rust, Go, TypeScript, JavaScript, Ruby, PHP and Python code of one
repository and writes a map of its architecture into the repository, in
`docs/ikarita/`: one markdown page for each part, with its description, its files and its
relations to the other parts. The map is made from the code, so it is
always current. CI checks that the committed map is the map of the code.

**ikarita itself uses no LLM.** It reads your code and draws the map.

## Status

**Alpha.** The published version is `0.1.0-alpha.38`. It writes and checks
the map, keeps it current with git hooks and a CI job, opens it as an
interactive page (`ikarita open`), shares it as a locked link
(`ikarita share`), and installs a skill for agents (`ikarita skill`).
The commands and the format of the map can still change before `0.1.0`.

New since `0.1.0-alpha.37`: in a Next.js app, the first picture shows which file signs people
in, which one sends the e-mails and which one takes payments. And `ikarita open` in a terminal
shows the page before the dates of the descriptions are ready. A broken file no longer removes
your descriptions: see "Fixed".

**The folder of the helpers of a Next.js app is open when it hides a way.** Before, `lib/` was
one closed box. In [boxyhq/saas-starter-kit](https://github.com/boxyhq/saas-starter-kit) you
now see inside it, with no click:

- `nextAuth.ts` `signs in`. From there the lines go through `email/sendMagicLink.ts` and
  `accountLock.ts` to `email/sendEmail.ts`, which `sends e-mails`.
- `stripe.ts` `takes payments`, `recaptcha.ts` asks `www.google.com`, and `prisma.ts` and
  `permissions.ts` ask the database. `+37 more` opens the complete folder.

The rows come from what the code does, never from the name of a file. The folder opens in a
Next.js app when one of these is in it:

- a way from the file that sets up a sign-in library to a file that calls a service. The
  libraries are Better Auth, NextAuth (Auth.js), Clerk, AuthKit of WorkOS, Auth0 and Lucia;
- two or more files that call a service.

Only one folder opens, with at most 8 rows. It stays one box when the picture would be too
small to read. **A sign-in that you wrote by hand, or with another library, is not found:** no
row says `signs in`. The files that call a service still have their rows.

**`ikarita open` is faster at the first time:**

- **The page does not wait.** The card of a part says when the comment that describes it last
  changed. ikarita asks git for each of these dates. Before, the page waited for all of them,
  and again after each commit. In a generated repository with 5 000 described files, the page
  opens after 2.0 s; it took 29.7 s.
- **The date comes after the rest of the card.** The card shows the description at once. The
  other dates are made while you look at the map.
- **After a commit, only some dates are asked again:** the ones of the files that the new
  commits changed. The others stay.
- **`Share` waits for all dates,** because a shared map has them. Directly after the first
  `ikarita open` of a very large repository this can take about as long as the page took
  before: 24 s in the same repository. The page says that it waits.
- `ikarita open --out` and `ikarita share` still wait for all dates the first time.

This is for comments in the code, in each language. A description that `ikarita describe`
wrote has its own date and never waited.

**Fixed:**

- **A broken file no longer removes your descriptions.** When you committed, for example, a
  `package.json` with a conflict mark of git, ikarita removed the texts that `ikarita describe`
  had written for its parts. After the repair, the parts came back with no text. Now the texts
  stay, and the terminal names the file to repair.
  - **To get a lost text back,** take the description file from the commit before the loss: the
    guide has the two commands, in
    [Keep it current](https://ikarita.dev/guide/keep-it-current).
  - **What still goes:** when you delete an ordinary code file, or leave it empty, its
    description goes too, as before.
- **Each line to a service has its word,** for example `sends e-mails`. At the edge of the
  picture the word could be missing. This is for each framework whose path of a request is on
  the map.
- **A service that only a library of the repository calls has its line,** for example the
  e-mail server behind `packages/mail`. Before, its box had no line.
- **When you select an open folder in `Impact`,** the parts inside it have their normal look.
  Before, they were dim, as if they had no relation with it.

**Fixed:**

- In a Next.js app, a call of another library was read as a query when its name was the one
  of a Drizzle table: `stripe.checkout.sessions.create` was a write to the table `sessions`.
  The picture had a line from this file to the database. Both are gone.
- In a repository with a Next.js app and an app of another framework, the card of a commit
  that changes both could say `No address uses another table, service or page.` ikarita does
  not compare the addresses of Next.js yet, so the card does not say it any more.

What each app has now:

| | CakePHP, Laravel | Ruby on Rails | Next.js | Rust: Axum | Go: net/http, chi, Gin, Echo, gorilla/mux | Another framework |
| --- | --- | --- | --- | --- | --- | --- |
| The path of a request | yes | yes | yes, with the tables of Prisma and Drizzle | yes | yes | no: a box for each top folder |
| Addresses to check | yes | yes | yes | yes | yes | no |
| Follow one address | yes | not yet | yes, with the tables of Prisma and Drizzle | yes, with the tables of SQL text (not of Diesel or SeaORM) | not yet | no |
| Where and why the code changed | yes | yes | yes | yes | yes | yes, without the way of a request |
| Different now | yes | not yet | not yet | yes | not yet | no |
| Where a table is made | yes, from the migrations and SQL files | not yet | not yet | yes, from SQL files and SQL text (not from Diesel or SeaORM) | not yet | no |
| The columns of a table, and a query to copy | not yet | not yet | not yet | yes, from SQL files and SQL text (not from Diesel or SeaORM) | not yet | no |
| The tables that a foreign key joins with a table | not yet | not yet | not yet | yes, from SQL files and SQL text (not from Diesel or SeaORM) | not yet | no |

**Not there yet for CakePHP and Laravel:** the columns of a table with the query to copy, and
the tables that a foreign key joins with it.

**Not there yet for Rails:** the way of one address and what is different for it, and the
place that makes a table, with its columns.

**Not there yet for Next.js:** what is different for one address, the tables of another library or
of SQL text, and the addresses of `rewrites`, `redirects` or a custom server.

**Another framework** is, for example, Symfony, Django, FastAPI, Flask, Nuxt,
SvelteKit, Astro, Remix, Express, Sinatra, Hanami, Actix, Rocket or Fiber. The map
says in "What the map did not look for" that it does not have the path of a request
for them.

### When you update from `0.1.0-alpha.37`

The committed map changes one time, and only its version:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.37` until you commit the new map.
- With `0.1.0-alpha.38`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.38`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 10 (`ikarita map --json`).

An update from `0.1.0-alpha.35` or older changes more, for example the pages of a
Rails app: see the
[README of 0.1.0-alpha.36](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.36/README.md#status).

### What ikarita reads

ikarita reads Rust, Go, TypeScript, JavaScript, Ruby, PHP and Python, Wrangler
files and `vercel.json`, on any host: the catalog has 82 services and
database engines and their packages on npm, crates.io, Go modules,
RubyGems, Packagist and PyPI, and the hosts of their APIs. These sources are not
read yet:

- An address whose host is made at run time, for example from a variable
  or a configuration file. The first page of the map names the file.
- The routes of Express, Hono, Fastify, Remix and React Router, and the
  server routes of Nuxt.
- A job of another scheduler than Wrangler, `vercel.json`, Solid Queue,
  sidekiq-cron, sidekiq-scheduler, whenever, Laravel, Symfony, Celery
  beat, APScheduler and Airflow, for example a cron of a server or a timer
  in code.
- The code of another language, for example Java or C#. The map
  names it with its number of files, for example `not read: Java 40
  files`.

What ikarita does not find yet is in "Known limits".

## Install

ikarita runs on macOS and Linux, on arm64 and x86-64. Windows is not
supported yet.

### With your agent

Paste this line into Claude Code, Codex or another coding agent, in your
repository:

```text
Read https://ikarita.dev/setup.md and follow it.
```

The agent looks at what is there, shows you a list and stops. It installs
after your yes, opens the map, and reports. Nothing is installed or changed
until you say yes: no `sudo`, no password, and no change in your code. The
[guide](https://ikarita.dev/guide/#agent) shows an example of the list, and
you can read [setup.md](https://ikarita.dev/setup.md) before you paste it.

### In your terminal

On macOS and Linux, with no Rust:

```sh
curl -fsSL https://ikarita.dev/install.sh | sh
```

The [install script](https://ikarita.dev/install.sh) downloads the binary
of the release from GitHub, checks its SHA-256 against `SHA256SUMS`, and
puts it in `~/.local/bin`. A wrong checksum stops it, and it installs
nothing. Then it runs `ikarita skill`, which installs the skill for your
coding agents. It needs no `sudo` and changes no shell profile: when the
folder is not in your `PATH`, it prints the line to add.
`IKARITA_VERSION=<version>` installs another version,
`IKARITA_INSTALL_DIR=<folder>` another folder, and `IKARITA_NO_SKILL=1`
no skill (`curl -fsSL https://ikarita.dev/install.sh | IKARITA_NO_SKILL=1 sh`).

With Rust, `cargo install` builds ikarita in one to two minutes. It needs
Rust 1.89 or later and a C compiler:

```sh
cargo install ikarita --locked --version 0.1.0-alpha.38
```

With [cargo-binstall](https://github.com/cargo-bins/cargo-binstall#installation),
an extra tool of cargo, there is no build:

```sh
cargo binstall ikarita@0.1.0-alpha.38
```

Each version is a pre-release for now, so both cargo commands name it.

ikarita needs git 2.31 or later. To read Rust code it also needs `cargo`,
and to read Go code it uses `go` when the computer has it: with no `go`,
or an old one, it reads the files alone and says so. TypeScript,
JavaScript, Ruby, PHP and Python need nothing more, not even Node.js,
Ruby, PHP, Composer or Python.

The reference of the commands for an agent is
[llms.txt](https://ikarita.dev/llms.txt).

### Binaries

Each release on
[GitHub Releases](https://github.com/ikarita-dev/ikarita/releases) also
has a binary for macOS and Linux, on arm64 and on x86-64:
`ikarita-<version>-<target>.tar.gz` for the targets
`aarch64-apple-darwin`, `x86_64-apple-darwin`,
`aarch64-unknown-linux-musl` and `x86_64-unknown-linux-musl`. The Linux
binaries are static, so they run on each distribution. Each archive holds
the binary `ikarita`, the two licences and this README. Check an archive
before you use it, then put `ikarita` in a folder on your `PATH`:

```sh
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify ikarita-<version>-<target>.tar.gz --repo ikarita-dev/ikarita
tar -xzf ikarita-<version>-<target>.tar.gz ikarita
```

On macOS, use `shasum -a 256 -c SHA256SUMS --ignore-missing`. A binary
of a release and a `cargo install` from crates.io are release builds;
a build from a clone is not ("Known limits").

## Use

The [guide](https://ikarita.dev/guide/) shows each step with its output.

Run the commands inside a git repository:

```sh
ikarita map                     # write the map to docs/ikarita/
ikarita map --dry-run           # see which pages would change; write nothing
ikarita map --json --dry-run    # the map data as JSON, for an agent
ikarita check                   # exit 1 when docs/ikarita/ is not current
ikarita check --base HEAD~1     # also name each changed part with no description
ikarita describe <part> <text>  # write the description of a part
ikarita open                    # the interactive map in the browser
ikarita open --out map.html     # the same page as a file to send
ikarita share --days 7          # a locked link that stops in 7 days
ikarita unshare <link>          # delete that link now
ikarita skill                   # install the skill again, or in --dir
```

Commit `docs/ikarita/` with the code. Do not edit it by hand. In CI, run
`ikarita check`: it fails when the map is not the map of the code.
Run `ikarita --help`
and `ikarita <command> --help` for each option.

`ikarita open` writes one page that holds everything in the cache folder
of the user and opens it in the browser. In a terminal, a small server
on `127.0.0.1` sends the page and waits, so the page can save the
descriptions that you edit, and commit them; stop it with Ctrl+C. The page contacts nothing else until you click its
button `Share`. One click locks the map in the browser,
sends only the locked map to the share service, copies the link and
shows when the link stops, with a button to delete it. With no network,
the page shows the command to run instead.
In a terminal, the view `Change` also lists the commits with the reason from
their messages. Only this server gives the messages, and only to its own page.
`ikarita share` sends the same snapshot to a share service, locked on
your computer, and prints a link. In both ways the key is only in the
part of the link after `#`, so the service cannot read the map. Each
person who has the complete link can open the map until the link stops
(30 days by default, at most 90).
A shared map holds the names of the files of your commits, also of the hidden
files, new code that has its own box, and a new manifest such as
`package.json`. It names and counts no other file that is in no commit, and it never holds the text of a file. Only the computer that made a share
can delete it early: `ikarita share --list` shows the shares of the
command, and the message of the page deletes a share of the page.
`share` and `unshare` are the only commands that use the network.
The first `ikarita map` installs a skill that tells an agent how to read
and keep the map (below). `ikarita skill` installs it again, or in the
folder of another agent tool with `--dir`.

### The first map sets up the repository

The first `ikarita map` in a repository also does these steps:

- It installs four git hooks in `.git/hooks`: `pre-commit`,
  `pre-merge-commit`, `post-commit` and `post-merge`. They write the map
  again at each commit and merge, so run no `ikarita map` before a
  commit. A hook never stops a commit. A hook that was there moves to
  `.git/hooks/before-ikarita/` and still runs. Each other clone gets the
  hooks at its first `map`, `check` or `open`. With `core.hooksPath`, or
  with the script of a hook manager (husky, lefthook, the pre-commit
  framework), ikarita writes no hook by itself: `map` and `check` print
  one line, `ikarita: the map does not update at each commit: …`, which
  names `ikarita hooks`. Run it one time. For a folder of hooks outside
  the repository, such as `~/.githooks` for all your repositories, it
  adds the four hooks of ikarita there. A hook that was there moves to
  `before-ikarita/` in that folder and still runs, and in a repository
  with no map the hooks do nothing. For a hook manager or a folder inside
  the repository, it prints the line to add to each hook (for the
  pre-commit framework, an item of `repos:` in `.pre-commit-config.yaml`).
- It sets the merge driver `ikarita` in the git setting of the clone. At
  a merge, a map page keeps the version of the current branch, and the
  hook makes the map of the merge.
- It writes `.github/workflows/ikarita.yml`, a CI job that runs
  `ikarita check` at each push and pull request, with the base commit of
  the change. Commit it. At a new version of ikarita, a file that you did
  not change is written again; in a file that you changed, only the line
  `IKARITA_VERSION` changes. A file of `0.1.0-alpha.8` or older that you
  changed gives no base commit, so the check of the descriptions does
  not run. To add it, give the step that runs `ikarita check` the
  variable `IKARITA_BASE` with the value
  `${{ github.event_name == 'pull_request' && 'HEAD^1' || github.event.before }}`,
  and give the checkout `fetch-depth: 0`.
- It installs the skill for agents in `~/.claude/skills/ikarita/` and
  `~/.agents/skills/ikarita/`, each only when `~/.claude` or `~/.agents`
  is there, and prints where. It never writes over a skill that ikarita
  did not write. After an update of ikarita, the next `map` updates the
  skill. It does nothing in CI, with `ikarita map --no-skill`, or when
  `IKARITA_NO_SKILL=1` is set.

### Descriptions are part of the work

Each description goes into a description file in
`docs/ikarita/descriptions/`, one file for each app, for each language. No
code file changes, and there is nothing to choose or to set up. ikarita
cannot make an agent read the map, so it makes a missing description hard
to miss:

- **An agent describes each part that it changes:**
  `ikarita describe <path> "<what it does>" --by <tool>/<model>`. The first
  sentence is the text of the box. The entry keeps who wrote the text,
  when, for which commit, and a hash of the code. When the code changes
  after the text, the card says so in one quiet line; no check fails on
  it, and nobody must confirm a text. An entry follows its part when git
  renames the file.
- **A person** can click `Edit` or `Add a description` on a card of
  `ikarita open`, save, and commit only that file.
- **A doc comment that exists** (`//!`, `// Package …`, `/** @file … */`,
  `#` lines above a Ruby class, `/** … */` above a PHP class, the docstring of a Python module) is also the description of its part. When a
  part has both, the box shows the text of the description file, and the
  card shows both. `ikarita describe --import` copies the doc comments into
  the description files; it changes no code file. You can delete the old
  comments after it: a change of only comments is no change of the code.
- **To keep the texts only on your computer**, let git ignore
  `docs/ikarita/descriptions/`. Then `ikarita open` and `ikarita share` show
  them, the committed map does not hold them, and nothing asks for one.
- **A map that you share** says "a person", never the name of the person
  who wrote a text.
- Each `ikarita map` writes a short block of rules for any agent into
  `AGENTS.md` at the root, between `<!-- ikarita:start … -->` and
  `<!-- ikarita:end -->`, and keeps it current: read `docs/ikarita/`
  before you change code, write the description of each part that you
  change and that has none, and write the reason in the body of each commit. It makes
  `AGENTS.md` when there is none, and never changes a line outside the
  block. It writes the block into
  `CLAUDE.md` too, only when that file exists and does not import
  `AGENTS.md` (`@AGENTS.md`). The hook puts the block into the commit
  only when the file has no other change that is not staged. It does
  nothing in CI, with `ikarita map --no-agents`, or when
  `IKARITA_NO_AGENTS=1` is set.
- Each commit prints one line for each part that it changes and that has
  no description:
  `ikarita: no description: src/refunds.rs. Run: ikarita describe src/refunds.rs "<what it does>" --by <you>`
  The commit passes.
- `ikarita check` in CI names these parts as warnings. A team that wants the
  check to fail on them writes `required = true` under `[descriptions]` in
  `ikarita.toml` at the root. Only the parts that the change touches count,
  so a repository with many parts with no description can start at once.
  The variable `IKARITA_DESCRIPTIONS` (`warn` or `fail`) in the settings of
  the GitHub repository, or `ikarita check --descriptions warn`, wins over
  the file.

### When a hook replaces a commit

At a merge, a cherry-pick or a revert, git makes the commit before the
hook can add the map. So the hook replaces that new commit with the same
commit plus the map: the same parents, message, author, committer and
signing key. It prints
`ikarita: the map was added to the commit <old>; it is now <new>.`
The commit exists only in your clone at that time, so no shared history
changes. When ikarita cannot copy the commit exactly (for example a
commit signed with a key that is not your default key), it replaces
nothing and says so; CI then finds the old map.

To undo a merge or a pick that ikarita replaced, reset to `ORIG_HEAD`
(after a merge) or, right after it, to `HEAD@{2}`. `HEAD@{1}` is the
replaced commit, not the commit before. The entry of `git reflog` names
the commit to reset to.

### Remove the hooks

ikarita has no command that removes the hooks. In each clone:

1. Delete the four scripts that ikarita wrote: `.git/hooks/pre-commit`,
   `pre-merge-commit`, `post-commit` and `post-merge`, each only when its
   second line starts with `# Written by ikarita`.
2. Move each `.git/hooks/before-ikarita/<event>` back to
   `.git/hooks/<event>`.
3. Remove the merge driver:
   `git config --local --remove-section merge.ikarita`.

The next `ikarita map`, `check`, `open` or `share` installs the hooks and
the merge driver again while the repository has `docs/ikarita/`. No option
of ikarita stops this.

The hooks that `ikarita hooks` added to a shared folder, such as
`~/.githooks`, go in the same way: in that folder, delete each of the
four files whose second line starts with `# Written by ikarita`, and
move each `before-ikarita/<event>` back. Only `ikarita hooks` writes
there, so they do not come back. To stop using ikarita in a repository, also
remove `docs/ikarita/`, `.github/workflows/ikarita.yml` and the block of
ikarita in `AGENTS.md` in a commit.

## How it works

ikarita reads the code with seven readers: Rust (the crates and modules of
a Cargo workspace), Go (the modules and packages), TypeScript and
JavaScript (the apps, their folders, their code files, the script blocks
of their Vue, Svelte and Astro components, the pages and routes of
Next.js, Astro and SvelteKit, and the pages of Nuxt), Ruby (the gems,
the Rails apps and engines, the Rack apps and the Ruby programs, their
folders and files, their `require` and constant names, the routes and
views of Rails, the associations of the models and the jobs of their
schedule files), PHP (the Laravel, Symfony and CakePHP apps, the Composer
packages and the plain PHP websites, their folders and files, their class
names and `require`, and the routes, views, commands and schedules of the
frameworks), Python (the Django, FastAPI and Flask apps, the packages and
the scripts, their folders and files, their imports, and the routes,
templates and commands of the frameworks) and Wrangler
(the data stores of the Workers, the websites that they serve, and
their crons and queue consumers). The TypeScript and JavaScript reader
also reads the crons of `vercel.json`. The Rust, Go, and TypeScript and
JavaScript readers also give the packages and the addresses that the
code uses; the Ruby reader gives the gems, the variables and the
addresses, and the PHP reader the Composer packages, the variables, the
addresses and the default database engine. The Python reader gives the
packages of PyPI, the variables, the addresses and the default database
engine. The
TypeScript and JavaScript reader also reads the import map of a Rails or a
Symfony app. The core finds in them the packages and the hosts of the
catalog of outside services and databases (`crates/model/catalog/`). A reader only reads files; the Rust reader also runs `cargo metadata`, and
the Go reader `go list`. No reader builds or runs your code. The TypeScript and
JavaScript reader and the readers of Ruby, PHP, Python, Go and Rust also give the static
folder of a website or a program and the paths of the files that the code reads; the core finds
the content folders from these paths. The core
turns the facts of the readers into the map data: the parts, their
relations, the parts inside each part and the place of each box. The same map data gives
the committed map in `docs/ikarita/` (markdown pages with Mermaid
pictures) and the interactive page of `ikarita open`. So the two can
never disagree.

The map has no date and nothing of your computer: the same code gives
the same bytes on each computer. That is why `ikarita check` can compare
the committed map with the map of the code. The git hooks
write the map again at each commit, and the CI job runs `ikarita check`
at each push and pull request.

`ikarita map`, `check`, `open` and `skill` never use the network. Only
`share` and `unshare` do, and the page of `open` after a click on
`Share`, only to its share service: the content policy of the page
allows no other address.

## The share service

`ikarita share`, and the button `Share` of the page of `ikarita open`,
lock the snapshot on your computer (AES-256-GCM, with a new key for each
share) and send only the locked bytes to a share service. The key is in the part of the link after `#`, which a browser
never sends, so the service cannot read the map. The service keeps each
share until it stops (at most 90 days) and serves the view of each
released version at `/v/<version>/`, so an old link still opens.

The service of the project is `https://ikarita.dev`. Each release deploys
it before the tool of that version is published, so the service can
always show a share of a published version.

### Host your own service

The service is one Cloudflare Worker with one R2 bucket, in
`share-service/` of this repository, with the same licence. A company
can host its own:

1. Deploy the Worker of the commit of a release with its own bucket, its
   own domain and its own report address (`npx wrangler deploy --domain
   <domain> --var REPORT_ADDRESS:<address>` in `share-service/`, after
   `npm ci`), and add the rule that deletes old shares:
   `npx wrangler r2 bucket lifecycle add ikarita-shares expire-shares shares/ --expire-days 91`.
2. Put the routes `/s/*` and `GET /api/v1/shares/*` behind its own
   sign-in. `POST /api/v1/shares` and `DELETE /api/v1/shares/*` stay
   open to the network of the company: the tool sends no sign-in header,
   and they carry only locked bytes.
3. Set `IKARITA_SHARE_SERVICE=https://<domain>` on the computers of the
   developers, or use `ikarita share --service https://<domain>` and
   `ikarita open --service https://<domain>`.
4. The button `Share` of the local page posts from a page of a file
   (`Origin: null`), so the service answers it with CORS on its two write
   routes while its variable `LOCAL_PAGES` is `on`. Any web page can send
   the same requests, so a service whose upload is open to the network
   of the company can set `LOCAL_PAGES` to `off`: then the page shows the
   `ikarita share` command.

The details are in
[the spec of the service](https://github.com/ikarita-dev/ikarita/blob/main/docs/spec/14f-share-service-safety.md).

## Known limits

This alpha has these known limits:

- There is no version for Windows and no Homebrew formula yet.
- The readers of code parse in a child process. On macOS this child
  has no memory limit, because macOS does not enforce one: a hostile
  file can make it use some hundreds of megabytes. The child gives its
  memory back when it ends.
- The Rust reader keeps at most 10 000 different paths of one file.
  Over this budget, the map does not show all the relations of that file
  and says so. The largest real file that we measured has about 3 000.
- The Rust reader does not read a file when one function has a very long
  list of some forms: about 20 000 `match` arms such as `1 | 7 => { x }`,
  or about 6 600 arms with an `if` or branches `else if`. A long list of
  plain arms (`1 => "one",`) is read. The map says that it did not read
  the file, and maps the other files. People do not write such code, but
  generated code can reach it. The
  [spec of the reader](https://github.com/ikarita-dev/ikarita/blob/main/docs/spec/04a-rust-reader.md)
  has the measured numbers.

Each limit has an issue in
[docs/issues](https://github.com/ikarita-dev/ikarita/tree/main/docs/issues).

The map shows the outside services and the databases that a package of
its catalog names, on npm, crates.io, Go modules, RubyGems,
Packagist and PyPI, and the
databases, queues and buckets of a Wrangler file of Cloudflare. It does
not show yet:

- an outside service or a database that no package or host of the
  catalog names, when the code reaches it with no request call;
- a service that the code reaches by an address from configuration or a
  variable;
- the engine of a database that only a configuration file names, for
  example `drizzle.config.ts`, `sqlc.yaml` or a Compose file.

The jobs come only from declared schedules: the crons and the queue
consumers of a Wrangler file, the crons of `vercel.json`, and the
schedule files of Solid Queue, sidekiq-cron, sidekiq-scheduler and
whenever, the schedules that the code of a Laravel or a Symfony app
declares, and the schedules of Celery beat, APScheduler and Airflow. A cron
of a server, a timer in code, another scheduler package and the jobs of
other hosts are not on the map. A schedule of GitHub Actions is CI, not a
job of the app. The first page of the map lists what the map did not look
for.

The map shows the content folders that TypeScript, JavaScript, Ruby, PHP,
Python, Go and Rust code reads, and the static folders of their websites
and programs, also the assets folder of a Cloudflare Worker. It does not
show yet:

- in Go, a static folder of a library other than net/http, Gin, Echo and
  Fiber; in Rust, of a library other than tower-http, Actix, Rocket, Warp,
  rust-embed and include_dir;
- in Rust, a folder that the code names inside another macro, for example
  `lazy_static!`;
- in Go and Rust, `shown at` for the routes of Fiber, Actix, Rocket and
  Warp: the map does not have these routes yet;
- a folder of Go or Rust code whose path fits two places of the
  repository. The first page of the map names the call;
- a content folder whose path is not a fixed text in the code. The first
  page of the map names the call;
- a static folder that a configuration moves, for example `publicDir` of
  Vite;
- in `shown at`, a page that is more than 6 steps from the file that
  reads the folder.

For TypeScript and JavaScript, the map shows the apps, their folders and
code files, and the imports between them. It does not find yet:

- the routes of Express, Hono, Fastify, Remix and React Router, and the
  server routes of Nuxt (the pages and routes of Next.js, Astro and
  SvelteKit, and the pages of Nuxt, are on the map);
- the code that uses a database of a Wrangler file of Cloudflare;
- a call by path through `useSWR`;
- the template of a Vue, Svelte or Astro component: a component that a
  template uses with no import line (global registration, the
  auto-imports of Nuxt) has no line to it. The first page of the map says
  so.

For Ruby, the map shows the apps, their folders and `.rb` files, the
lines of `require`, of constant names and of the associations, the routes
of `config/routes.rb` and the views of Rails, the jobs of the schedule
files, the services of the gems and of the addresses, and the import map.
It does not find yet:

- the routes that a gem adds with a method (`devise_for`), and an
  inflection rule with a complex regular expression. The first page of the
  map names each one at its line. A part of a route that the code gives
  only when it runs shows as `…`;
- a `render` whose name is not a fixed text, and the links of a view
  (`link_to`);
- the queries of Active Record: the map names the table of a model, not which
  action reads or writes it;
- a constant that Ruby finds through an ancestor of a class, or by a
  name in a string (`constantize`, `const_get`). The lines of constant
  names are approximate, and the first page of the map says so;
- Rake tasks, Action Cable channels and mailer previews.

For PHP, the map shows the apps of Laravel, Symfony, CakePHP and other
PHP programs with a `composer.json`, the Composer packages and the plain
PHP websites. It shows their folders and `.php` files, a line for each
class name that Composer can load, the names that CakePHP finds by its
convention, `require` of a fixed path, the services of the packages, and
the static folder. The first picture of a Laravel or a CakePHP app follows
a request: the routes, the code that answers, the data, the templates and
the files for the browser, each in its folder. The JavaScript that the app builds is inside its box.
The card of a controller of Laravel, Symfony or CakePHP lists its routes
and its views, and the card of a command its name. A part of a route that
the code gives only when it runs shows as `…`. The declared schedules of
Laravel and Symfony are jobs. The map also shows the services that PHP
code reaches by an address, the content folders that it reads, and a line
from the JavaScript of an app to the route that answers its call.
ikarita runs no PHP code and never opens `.env`. When only
`.env.example` or the configuration names the database engine, the card
says that it is a default. It does not find yet:

- the routes that a package adds (`Auth::routes()`, Filament, API
  Platform, a Symfony bundle) and the routes of another framework, for
  example Slim. The first page of the map names each place that it found;
- in CakePHP, an action that comes from a base class or a trait, and the
  routes that a function of the project adds. The first page of the map
  names each controller that no route reaches;
- a schedule whose time or command the code makes when it runs, and the
  schedules of CakePHP, which has none in its code;
- the content of a Blade, Twig or CakePHP template;
- a class that a service container, a facade, a hook or a name in a
  string gives, so the hooks of WordPress and Drupal and the XML
  configuration of Magento give no line;
- SQL tables: an Eloquent model or a Doctrine entity is a file of the map.

For Python, the map shows Django projects, FastAPI and Flask apps,
Streamlit and Gradio apps, MCP servers, packages, command-line programs
and folders of scripts with no manifest. It shows their folders and `.py`
files, a line for each import (also one in a function or for types only),
the models and modules that Django and SQLAlchemy name in a string, the
services of the packages (also the AI services and the vector databases),
the database engine and the static folders. An import of a name that an
`__init__.py` repeats goes to the file that defines the name. ikarita runs
no Python code and never opens `.env`. The card of a file lists the routes
that it answers in Django, Django REST framework, FastAPI and Flask, with
the prefix of each router, the templates that it shows, the pages of
Streamlit, the commands of the manifest, Django, Click, Typer and Flask, and
the tools of an MCP server. A part of a route that the code gives only when
it runs shows as `…`. The schedules of Celery beat, APScheduler and Airflow
are job boxes, with a line to their code. A request to a fixed address gives
a line to the service of its host. A folder that the code reads (data,
prompts, a trained model) is a box that says where it is shown. Each
notebook is a box with its title and its imports; ikarita never reads an
output. A call such as `fetch("/api/items")` of a website beside the app
gives a dashed line to the route that answers. It does not find yet:

- a schedule whose time comes from a name or the environment, or that a
  database holds;
- the routes that a package or a function adds, for example Flask-RESTful
  and `include("allauth.urls")`: the map shows the address or names the
  place;
- the commands of `argparse`, the resources and prompts of an MCP server,
  and the tools of the older class `Server`;
- a function that a signal, a plugin or a name in another string gives;
- other web frameworks, for example Tornado, Sanic, Litestar and Django
  Ninja: their apps have a box, files and lines, with no word of their own;
- SQL tables: a Django or SQLAlchemy model is a class of a file of the map.

Tests, scripts, configuration files and helpers that only a script uses
are left out. The card of the app gives their numbers. The map names each
language that it cannot read, for example `not read: Shell 10 files`.

A folder with many layers of imports opens small. In `example-fleet`,
`crates/` (24 parts in six layers) opens at 63 % in a window of
1440 × 900, and a large folder inside an app, for example one with 18
files, at about 51 % with the card open. Make it larger with Ctrl or Cmd
and the wheel. In a window of 1024 × 768 the text is small: the first picture
of a small CakePHP app opens at about 66 %. The page needs a window at least
1024 px wide; a narrower window scrolls it sideways.

The path of a request is on the map for CakePHP, Laravel, Rails, Next.js, Axum, and Go
with net/http, chi, Gin, Echo or gorilla/mux. An app of another framework has the
boxes of its top folders. These limits stay:

- in a Laravel app with its models directly in `app/`, the picture shows no box
  for the data. A CakePHP plugin with its own routes is a quiet box;
- in Rails, a table counts only when the model names it with a fixed text, or when
  a schema in `db/` has it. An engine with its own routes has its own picture;
- in Next.js, a sign-in that the app writes by hand, or with a library that is not in the list
  of "Status", has no row that says `signs in`;
- in Next.js, the tables come from Prisma and Drizzle, not from another library and not
  from SQL text. The address of a call that the code makes from a variable, a property or
  a function is not on the map, and a route of `rewrites`, `redirects` or a custom server
  is not read;
- in Rust, the tables come from SQL text (sqlx, rusqlite, tokio-postgres and
  others), not from Diesel and SeaORM, and the pages only from Askama;
- in Go, the tables come from SQL text and GORM, not from ent, Bun, XORM and
  Squirrel, and the pages from `html/template` and templ;
- in Go, a database that only a build tag adds is not on the map;
- in Rust and Go, a table counts only when a `CREATE TABLE` of the repository or
  a model of GORM names it. Else the map says `approximate`, or shows no table;
- in an app with many packages that answer, the picture is high, so it opens
  small.

The way of one address is only for CakePHP, Laravel, Next.js and Axum. It does not have:

- the code before the address: the sign-in, the permissions and the middleware;
- the events and the jobs that its code starts;
- a table that only a facade, an interface of a service container or a package
  reaches;
- the queries that the page itself starts.

In a Next.js app, the way of one address is complete only for some kinds of code. When the
map sees a gap, the card says it:

| The code of the app | The way |
| --- | --- |
| Prisma or Drizzle in the app itself, server actions, API routes, `fetch` with a fixed address | the tables and the services, also through a relation of a query |
| NextAuth or Better Auth | what the library runs says `Perhaps`: the e-mail, the check of a person, and its own tables when the app names them |
| SQL text, Supabase | the card says that it cannot name the table |
| a database or a service in another package of the repository | the card names the package and does not follow it |
| an address that the code makes from a variable | the card says it |
| a service that the map does not follow, through a package that gets a key, an address or a value of the environment | the last line of the way names the package |
| tRPC, a job, a layout, the middleware, or an address outside that the code makes itself | only the list "What the map does not follow" says it |

So for an app such as `nextjs/saas-starter` the way is almost complete, and for an app that
uses Supabase or has its database in a package it has mostly gaps.

"Different now" is for CakePHP, Laravel and Axum. It compares the tables, the services and the pages
that an address uses, so it does not see a new condition or a new text. An address that
the map finds no more can still be there: the card says `The map no longer finds`.

"Addresses to check" is for the same apps as the path of a request. The list does
not have an address that uses the file only through:

- in CakePHP and Laravel, an association or a relation of another table or model,
  a facade, an event, a queue, or a name that the code makes when it runs;
- in Rails, a gem, an object that the code does not name, or the code that starts
  the app or an engine;
- in Next.js, a URL that the code makes from a variable, a rewrite or a job;
- in Rust, a layer, a job, a function that a template calls or a trait of a
  library;
- in Go, the middleware of a router, an interface of a library, a function that a
  library or a template calls, a function in a field or a list, or a job or a
  goroutine that starts outside the request.

The text of a file shows only in `ikarita open` in a terminal. It has no colours,
and a file of more than 1 MB does not show.

The page holds the complete map, so a very large app makes a large page: the
largest that we measured has 11.8 MB. The list "Parts" shows at most 5 000 files
that have no part; above it, the deepest folders show only the number of their
files.

The hooks do not update the map at a rebase, at a cherry-pick
or a revert of several commits, at `git commit --no-verify`, or at a
merge on GitHub. The CI job then fails; run `ikarita map` and commit.

A build from source (a clone, `cargo install --path` or `--git`) is not
a release: crates.io can lack its version. So it writes no CI job file
and never raises the version of a map, and a new map gets its version
with `+source` (for example `0.1.0-alpha.38+source`). The first release
build (from crates.io, or a binary of a release) that runs on that map
gives it its own version and writes the CI job file. A map that a build
from source made with a newer version than this alpha still needs that
build until the version is published, because this alpha does not write
over it.

## The spec

The design record and the spec of ikarita v0 are in the repository:
[docs/spec](https://github.com/ikarita-dev/ikarita/tree/main/docs/spec).

## Licence

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

The map that ikarita makes of your repository belongs to you. The licence of
ikarita does not apply to it.

## Contribute

ikarita is built from its spec: read
[docs/spec](https://github.com/ikarita-dev/ikarita/tree/main/docs/spec)
before a change, and change the spec with the code. To build and test:

```sh
cargo build
cargo xtask ci     # the steps of the jobs lint and test of the CI
```

The tests need `cargo`, `go` and `git`. The tests of the share service
and of the page also need Node.js (the version of `.node-version`); the
CI job file `.github/workflows/ci.yml` gives their commands. ikarita
maps its own repository: commit `docs/ikarita/` with your change. A
reader of a new language is one new crate with its example repositories.

To report a vulnerability, do not open a public issue: follow
[SECURITY.md](https://github.com/ikarita-dev/ikarita/blob/main/SECURITY.md).

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
