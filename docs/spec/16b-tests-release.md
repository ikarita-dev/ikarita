---
type: Spec
title: "ikarita v0 spec — the repository of ikarita: the tests, the CI and the release"
description: "Collects the tests of each spec file into one plan: the suites, where they live, the tools that each needs, what the CI of the repository of ikarita runs on each push, and the steps of a release in their order."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-31T20:55:00+09:00" }
---

This file is the second of four files on the repository of ikarita. It
collects the tests that the spec files give into one plan, gives the CI of
the repository of ikarita, and gives the steps of a release.

Each spec file owns the content of its tests: the cases and what each
checks. This file owns where a test lives, what it needs, and when it
runs. The layout of the repository is in
[The repository of ikarita](/spec/16a-repository.md).

# The rules of all tests

- Each test is automatic and gives the same result at each run. A test
  that fails only sometimes is a defect, and it is repaired, not run again.
- The tests never use the network. The only exception is the tests of the
  share service and of `share` and `unshare`, which talk to the service in
  its local Workers runtime on `localhost`. The readers run `cargo` with
  `--offline` and `go` with `GOPROXY=off`
  ([The command runner](/spec/03e-command-runner.md)). On Linux, the tests
  of the commands also run in a network namespace with no network
  ([The commands: tests](/spec/10e-commands-tests.md)), made by
  `unshare --net --map-root-user`. Ubuntu 24.04 does not allow such a
  namespace for a user (AppArmor), so each Linux job of CI that runs the
  tests of the commands first runs
  `sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0`. With
  `CI=true`, the test fails when it cannot make the namespace. Elsewhere
  (macOS, or a Linux that does not allow it) it does not run, and it
  writes a note to standard error that the log of the test shows.
- A test that needs git makes a repository in a new temporary folder
  outside the repository of ikarita, with `GIT_CONFIG_GLOBAL=/dev/null`,
  `GIT_CONFIG_NOSYSTEM=1`, a fixed author and committer and fixed dates,
  and `HOME`, `XDG_CACHE_HOME`, `XDG_DATA_HOME` and `TMPDIR` inside that
  folder. git runs in it with no background work (`maintenance.auto=false`,
  `gc.auto=0`), so no git process changes the repository after a command,
  and with `user.useConfigOnly=true`, so git never guesses an identity
  from the user and the computer: a git call of a test with no identity
  fails on each computer, as on a runner of CI whose user has no name.
  It deletes the folder at the end. So the setting of the developer has
  no effect, and tests can run at the same time. git before 2.32 ignores
  `GIT_CONFIG_GLOBAL`; the empty `HOME` keeps the global file out.
- The tests never run an `ikarita` that is installed on the computer.
  The `PATH` that a test gives git and the binary is the `PATH` of the
  process with each folder that holds a file or a link named `ikarita`
  (or `ikarita.exe`) replaced by a folder of links to its other entries,
  so its `cargo` or `git` stays (`path_without_tool` in
  `tests/commands/tool_path.rs`). So "no `ikarita` on the `PATH`" is
  true on each computer, and a hook finds only the binary that the test
  chose. Before, an installed 0.1.0-alpha.1 made tests of the hooks and
  of the merge driver fail on the computer of a developer.
- A test writes a git setting that an old git does not know only when the
  git of the test supports it: SSH signing (`gpg.format ssh`) only with
  git 2.34 or later and an `ssh-keygen` that can sign. git 2.31 stops
  each call on a setting that it rejects.
- The process of the tests never opens for writing a file that a program
  will run (a fake program, a hook script, a copy of the binary). The
  tests start programs in many threads, and a started program keeps a
  copy of each open file of the tests until it runs its own program; if
  that copy is the new executable, the start of the executable fails with
  "text file busy" on Linux, also when git starts it as a hook. A
  `rename` does not help, and a retry does not help a start by git. So
  `cp`, another process, writes each executable from a text file that is
  never run, and exits before the test goes on.
- A test that compares a text with the spec puts the fixed version text
  of that spec in place of the version of the build: `0.0.0` in the
  committed map of an example
  ([The committed map: tests](/spec/09e-committed-map-tests.md)), and
  `0.1.0` in the help, the skill and the messages. So a new version
  changes no expected file.
- `IKARITA_UPDATE_EXAMPLES=1` makes the tests write each result over its
  expected file that exists, and `=new` also writes the expected files
  that do not exist yet ([Example repositories](/spec/03b-example-repositories.md)).
  Only the tests read this variable. The builder writes the files of an
  example at the build step that first needs it, makes its expected files
  one time with `=new`, reads them and commits them; from then on
  they are fixed ([The build order](/spec/16c-build-order.md) says which
  step adds which expected files).

# The suites

| Suite | Where | Command | Needs | Spec files |
| --- | --- | --- | --- | --- |
| Unit tests | each crate, in files named `tests.rs` next to the code | `cargo test` | `cargo` | each file |
| The example repositories | `tests/examples.rs` | `cargo test` | `cargo`, `go` | `03b`, `03d`, `04a`–`09e` |
| The commands | `tests/commands/` | `cargo test` | `cargo`, `go`, `git` | `10a`–`10e`, `15` |
| The speed | `tests/speed.rs` with `tests/speed/` | `cargo test` | `cargo`, `git` | `04a`, `05a`, `09a`, `19e`, `21d`, `22d`, `25b`, `27d`, `31d`, `32e` |
| Freshness and history | `tests/freshness/`, `tests/history/` | `cargo test` | `cargo`, `git` | `11a`–`11d`, `13a`, `13b` |
| The share service | the unit tests in `share-service/src/` (`*_tests.rs`, natively, with a stand-in of the runtime), and `tests/share.rs` with `tests/share/` (`test = false`) | `cargo test -p ikarita-share-service`; `cargo test --test share` | the above, Node.js, `npm ci` in `share-service/`, `worker-build` | `14b`, `14c`, `14e`, `14f` |
| The page | `tests/browser/` | `npm test` there | Node.js, Playwright and its browsers, a release build of `ikarita`, `cargo`, `go`, `git`, `wrangler` (M4) | `12a`–`12g`, `14a`, `14d`, `14e` |
| The repository | `xtask` | `cargo xtask lines`, `cargo xtask name`, `cargo xtask readme`, `cargo xtask mark` | `cargo`, `git` | `16a` |

`cargo test` with no option runs the first five suites. It needs only
`cargo`, `go` and `git`, which each developer of ikarita has.

## The example repositories

The test of `tests/examples.rs` runs each folder of `testdata/examples/`
as [Example repositories](/spec/03b-example-repositories.md) says: no
git, two runs, the same bytes. An example folder can hold these expected
files. An expected file that does not exist is not compared:

| File | Content | Owner |
| --- | --- | --- |
| `expected/map.json` | the map data | `02c` |
| `expected/docs/ikarita/` | the committed map | `09a`–`09e` |
| `expected/error.txt` | the message of an example that must stop | `03b` |
| `expected/messages.txt` | the warnings of an example | `09e` |
| `expected/places.json` | the places of each level | `08b` |
| `expected/change.json` | the change data against `<name>-before` | `07c` |
| `expected/impact.json` | the marks of the reference walk of the core, for each part that the page can select | `07d` |

Each file is compared byte for byte. The test also checks the rules that
the spec files add: the byte rules and the links of the committed map
(`09e`), the overlaps and the routes of the places (`08b`), and the time
of `example-fleet` (below). The reference walk of `07d` is in the core
crate and only the tests use it; the test of the page compares the
marks of the script with `expected/impact.json`.

An example that gives no map after 90 seconds stops the tests and says its
name (D1187). The folder `tests/examples/circles/` writes code for each
stack in which ten members each need all the others: properties, methods,
texts, routes, templates and types. Each of them must give a map too.

`ikarita map --dry-run` on `example-fleet` must end in less than 60
seconds. This is only a guard against a hang (D801); the speed tests
(below) find slower code.

## The commands, freshness and history

These tests run the built binary, as a person or a hook does:

- each command, each message, each help text, each JSON result, also
  `hook --json` with its result `hook { event, files, replaced, warnings }`
  ([The commands: tests](/spec/10e-commands-tests.md));
- each git event, each merge case, each git fact, the installation of the
  hooks, the setup, the CI job file and the versions
  ([Freshness: the CI job, the versions and the tests](/spec/11c-freshness-ci.md));
- the looks, the default compared point, `--since`, the export of a tree
  with a filter and with Git LFS, the cache
  ([The compared point](/spec/13a-compared-point.md));
- the age of each description, a change that is not committed, the time
  limit of a git call ([The age of a description](/spec/13b-description-age.md));
- the skill: "The tests of the skill" of
  [The commands: tests](/spec/10e-commands-tests.md).

A fake program on the `PATH` replaces a program that a test must control:
`open` or `xdg-open`, a `git` that prints an old version, a `cargo` that
waits.

Two tests run a real hook manager (`tests/freshness/real_managers.rs`):
`map` prints the one short line `hooks-missing` (D188), they add the
text of `hook-line-needed` that `ikarita hooks` prints, as a person
does, then a commit, a
commit with no `ikarita` on the `PATH` and a true merge go through the
hooks of the manager; each passes, and each commit has the right map
([Freshness: the setup](/spec/11b-freshness-setup.md)). The test of the
pre-commit framework needs `pre-commit` on the `PATH`, and the test of
lefthook needs `lefthook`; with no such program, the test returns with
a note. The job `test` on Linux x86-64 installs both (D200): the
pre-commit framework 4.7.0 with `pipx install pre-commit==4.7.0`, and
lefthook 2.3.3 with `pipx install lefthook==2.3.3` (pipx is on each
runner; a few seconds each; the package of lefthook on PyPI holds its
binary; only the version of each program is pinned, not the Python
dependencies of `pre-commit`). So a change that breaks the text that a
person adds to either manager fails in CI.

The debug build, and so each test, optimizes `tree-sitter`,
`tree-sitter-go`, `tree-sitter-language` and the Go reader
(`opt-level = 3` in the profile of each package in `Cargo.toml`; `cc`
builds their C code with the same level). Unoptimized, a parse of a
large Go file takes about four times longer, and on a slow runner a
test can pass the time limit of the parse child (D163, D200).

The debug build also optimizes `sha2`: the speed test of Python has 44 MB of
notebooks, and their hash without optimization took longer than their
parse. The test measured the build and not the tool.

## The speed tests

A speed test finds code that is slower, and not a machine that is slower
(D800). It compares no time with a number of seconds, because the shared
runner of macOS x86-64 takes up to four times the time of Linux, and up to
two times its own time of another day. On 2026-12-24 it passed two limits
with no slower code.

`tests/speed.rs` with `tests/speed/` makes two trees for each language, one
of 250 files and one of 1 000 files of about 5 KB, and runs `ikarita map
--json --dry-run` of the debug build on them in turns: Rust and Go (04a,
05a), TypeScript (19e, 21d, 22d: three kinds of tree), component files (25b),
Ruby (27d), PHP (31d) and Python (32e). It checks the counts of each map. It
measures the **time of the processor** for the run and for each process that
it starts (`times` of the shell), and not the time of the clock, which also
counts the wait for other programs.

| Test | The number | At most | What it finds |
| --- | --- | --- | --- |
| Growth of a language | the work of 1 000 files, divided by the work of 250 files | 4.0 (sound: 1.9 to 3.6) | a rule that grows with the square of the files |
| Share of a language | its work divided by the work of the other languages, against its usual share | 1.5 | one language that is about 2 times slower, also when its work grows in step with the files |
| All languages | their work divided by a fixed work, against the usual number | 2.5 | code of all languages that is about 3 times slower |
| Growth of the pages | the pages of 4 000 parts with 4 relations each against 1 000 parts, and of 1 000 parts with 40 relations against 250 | 12 and 8 (sound: 6.3 to 8.4 and 5 to 6.1) | a rule of the pages that grows faster than the pairs of parts |
| The pages | their work divided by the fixed work, against the usual number | 2.5 | pages that are about 3 times slower |

- **The other languages are the reference of one language**, because they do
  the same kind of work: files, git, a parse child. On the four kinds of
  runner of CI, a share was 0.79 to 1.20 of the share on the computer of the
  measures (the medians of three CI runs).
- **The fixed work** (`tests/speed/reference.rs`) has no code of the tool. It
  is another kind of work, so a machine changes this number more, and its
  limit is higher. Never change it: the usual numbers count it.
- **Rounds** (D800): a round measures each large tree two times and each
  small tree one time. When a number is over its limit, the test measures
  all of them again, at most 6 rounds, and compares the least work of each
  tree: another program can only add work. Sound code needs one round.
- **The guard** (D801): a run that takes more than 120 seconds by the clock
  is stopped, and the test fails. Only a hang or a very bad fault reaches it.
- **The faults that the tests found** (made in the product for the measure,
  then removed): each file compared with each other file, in one language and
  in all of them; the Python files read two times (1.8 times the work); all
  readers four times; the pages three times. Pages made two times are not
  found.
- The rules have their own tests on numbers (`tests/speed/rules.rs`): a
  machine that is 20 times slower gives no finding; a square, a language that
  is 2 times slower, and all languages 3 times slower give one.

**What no speed test sees:** all languages together less than about 2.5 times
slower; one language less than about 1.5 times slower; a square that adds less than
about half to two thirds of the work at 1 000 files; a cost that starts
only above 1 000 files; the size of a real repository. The goal of 1 second
(D318) is measured with the release build, by hand. A change that makes one
language slower or faster on purpose needs a new usual number in
`tests/speed/languages.rs`, with the reason in the commit.

The speed tests are in their own test binary (D495). Cargo runs the test
binaries one after the other, so no other test runs next to them. Each line
is on the standard error of the test process, so the log of CI shows it:
`speed: round 1 of 6: Python, growth (0.38 s to 1.19 s): 3.14 (at most 5)`.
A line above 5/6 of its limit has the word `NEAR`: it passes here, and it can fail on
another machine. A busy computer can also cause it, so run the test again. Before a
release, look for `NEAR` in the log and find the cause when it stays. In
`0.1.0-alpha.39` the addresses of JavaScript had 1.46 on one computer, and 1.70 and 1.66 on
two runners of CI: the reader went through each statement four times.

**The usual share is the middle of all machines** and not the number of one
computer, since a language takes more of the work on one kind of processor
than on another one. In the CI of `0.1.0-alpha.28` Python had 0.98 to 1.39 of
its usual share: 1.39 on the Intel Mac, near the limit of 1.5. Its number is
now 0.195 and not 0.176. PHP had 1.01 to 1.22, and its reader finds the tables
of each method since `0.1.0-alpha.29`, about 1.2 times the work. Its number is
now 0.310 and not 0.230. Five runs on one computer gave 0.282 for PHP and 0.160 for
Python. Ruby follows each route of Rails to its files since the list of addresses to
check (33h), and its number is now 0.200 and not 0.160 (D957).

**The measures** (2026-12-25, a computer of 10 cores): 20 runs on the quiet
computer and 20 runs with a loop on each core (a load of 17 to 53) all
passed, and 39 of the 40 needed one round. The growth of a language was 1.95
to 3.55. On the ARM runner of CI it was 3.63 to 4.19, because the start of the
tool is a small part of the work there; so the limit is 5 and not 4. Its share was 0.90 to 1.08 of the usual one on the quiet computer and
0.84 to 1.11 on the busy one. In three quiet runs other work probably started
in the middle: the share was 0.72 to 1.46 in two of them, and the third one passed
in its second round. Three runs on the slow cores only, up to 5 times slower,
passed in one round. In a complete `cargo xtask ci`, next to a build of
another program, sound code needed three rounds, so the limit is 6 and not 4.
The speed tests take about 32 s here. Before, they took
14 to 23 s, and the two tests of the core that moved took 5.5 s.

**The other limits in seconds** (D801) are guards against a hang or against
work that grows without end, or they test a time-out. On the computer of the
measures, sound work takes less than 3 % of each guard against slow work.

## The share service

`tests/share.rs` starts the service with `wrangler dev` (the local Workers
runtime `workerd`, with a local bucket) on a port of `localhost`,
and stops it at the end (the whole process group, so that no `workerd`
stays). It builds the Worker one time with `worker-build --release`,
makes the assets with `cargo xtask view <version> --out <folder>` in the
temporary folder of cargo (`CARGO_TARGET_TMPDIR`), with a copy of the
view under a second version, and runs the `wrangler.toml` of the service
with three changes: `main` names the built Worker, the assets are that
folder, and there is no build command, so that services can start at the
same time. The bucket of a test is a folder that the test removes at its
end; a test that starts the service again (the time offset) keeps the
same folder. The command is
`wrangler dev --config <file> --env test --ip 127.0.0.1 --port 0 --inspector-port 0 --persist-to <folder> --var TEST_NOW_OFFSET:<seconds>`,
with `WRANGLER_SEND_METRICS=false`; it needs no account and no sign-in.
The test chooses no port: with the port `0`, `workerd` binds each socket
to a free port in the same call, so that services that start at the same
time in parallel tests never take the same port (a port that the test
chose and released before the start could be taken in between). The test
reads the port from the line `Ready on http://127.0.0.1:<port>` of the
log of wrangler. A start fails at once when wrangler stops or reports
`Address already in use`; for the second, the test stops that process
group and starts the service again, at most three starts, and the
failure gives the log of each start.
Each request sends its own `CF-Connecting-IP`, so the limits of one
sender never stop a test. The scheduled handler runs through the path
`/cdn-cgi/local/scheduled` of the local runtime. It runs the tests of
[The share service](/spec/14b-share-service.md) and of
[Sharing: the commands](/spec/14c-share-commands.md) (step 20: the
tests of `share` and `unshare` run the built binary with `CI=true`, each
with a new service, so that the limit of 5 requests a minute of
`127.0.0.1` stops only the test of that limit; with small servers of the
test on `localhost`: one that records each request and passes it to the
service, so that the test sees the exact request, one that answers fixed
bytes, and one that never answers, for the time-out of 60 seconds; a
second assets folder with no view of this version, for `422`; and
privacy test 3 of `14a`: the locked bytes that the service stored, opened
with the key of the link, are the snapshot of `open --out` at the same
moment, except `made` and `mode`). The service runs
with `--env test`; a test moves the time of the service with
`TEST_NOW_OFFSET` (`14b`). The test of the exact rate limit is a unit
test of the Worker code, with a stand-in of the binding. The lock is
tested with its test vector ([Sharing: the lock](/spec/14d-share-lock.md))
in the unit tests of `ikarita-share`.

## The page

`tests/browser/` uses Playwright, with its version pinned in
`package-lock.json`. Its pages are made by `ikarita open --out` of the
same build, on `example-shop`, and on `example-fleet` with
`example-fleet-before` as the compared point
([Example repositories](/spec/03b-example-repositories.md)). It runs:

- the automatic check of the page and the other tests of
  [The grounds and the tests](/spec/12g-page-grounds-tests.md);
- the unlock of the test vector and of a snapshot of `example-fleet` that
  the tool locked, through the test page of the lock of the view crate
  ([Sharing: the lock](/spec/14d-share-lock.md));
- the measurement of the speed of
  [The grounds and the tests](/spec/12g-page-grounds-tests.md), in the
  job `browser` on `ubuntu-latest` with the Chromium of Playwright;
- the tests of [Sharing: the shared page](/spec/14e-shared-page.md),
  against `wrangler dev`.

Each runs in Chromium, Firefox and WebKit, the three engines of
Playwright. The CI installs the browsers in a step before the tests, so
no test downloads a browser. Safari itself is tested by hand before each
release.

No test of the page takes the page zoom of another one. Firefox keeps the
zoom by host name, for all the contexts of one browser, and on Linux Ctrl
and the wheel change it. So each page of a test with a frame has a host
name of its own ([issue 06](/issues/06-firefox-wheel-in-a-frame.md)). A
test that sends Ctrl or Cmd with the wheel, or a key of the zoom, to a
page that does not prevent it uses such a name, never `127.0.0.1`.

How it is built (step 17):

- `tests/browser/package.json` names `@playwright/test` with an exact
  version, and `package-lock.json` is committed; `npm ci` installs it.
  Playwright is the only test framework of the folder. Its files of code
  follow the rule of 350 lines (`16a`); the task `name` does not scan
  them (a folder `tests`).
- A global setup (`support/setup.js`) makes the pages before the tests:
  it needs `target/release/ikarita` (`cargo build --release --locked` at
  the root; it stops with that command when the binary is missing), copies
  each example and its `-before` example into a new temporary folder
  outside the repository, commits them with the isolated git of "The rules
  of all tests", and runs the tool there with `CI=true`, `open --out
  <page> --since HEAD~1`. It also makes a page with a start position, a
  page whose `origin` is on GitHub with a branch of `origin` that contains
  `HEAD` (so the places are links), and the page of the mode `local` of
  `open` with no `--out`. The pages are never committed; the folder is
  removed at the end.
- The project `page-file` runs the tests that need no browser (the size of
  the page: its data and HTML, and the style and the script of the page
  of `open --out` and of the local page, D336, D338; the privacy tests 1,
  2 and 4 of `14a`) one time; the projects
  `chromium`, `firefox` and `webkit` run the others. A test fails on each
  error of the script, each message of the console, each request and each
  violation of the content policy of its page. `support/test.js` gives each
  spec with a browser its `test`: it fails on an error that any page of the
  test does not catch, also when the test does not look for one (D1016). No
  test retries.
- The speed runs in each job `browser`, only in Chromium: each run of the
  first picture is a new page load, and a second test runs it with the
  CPU 4 times slower (D339). This second test compares the page with a
  fixed reference page in the same run, so it finds a slower page and not
  a slower runner (D712, `support/reference.js`). It measures again only when
  its own control fails, at most three times (D1169). `SPEED_TEST_CPU=8`
  stands for a slower machine: the result must be the same. A third test
  (`specs/speed-served.spec.js`) measures the page of the local server, with
  its first byte.
- The tests of the lock (`specs/lock.spec.js`, step 18) open the test
  page of the lock of the view crate from its folder, with the test
  vector of `ikarita-share`; the global setup also locks the snapshot of
  `example-fleet` with the example `lock` of `ikarita-share` (`cargo run`
  at the root; [Sharing: the lock](/spec/14d-share-lock.md), "The code").
  One message of the console is allowed there, only in Firefox: the
  warning `The execution of microtasks on this page was reordered to
  avoid unsafe execution.`, which Firefox writes for each stream of the
  Streams API that a page makes (also a bare `new TransformStream()`), so
  for each `DecompressionStream`. It is a note of the browser, not a
  defect of the page. Each other message still fails the test.
- The unit tests of the lock run in `cargo test`: the binary `ikarita`
  enables the feature `lock` of `ikarita-share`, so the default members
  build it with the lock.
- The tests of the shared page (`specs/shared.spec.js`, step 19) run
  against `wrangler dev`: the global setup (`support/service.js`) builds
  the Worker, makes the assets with `cargo xtask view --out`, stores the
  shares of the tests with the time offset 0, removes the view of one
  version, and starts the service again two days later, so that the page
  `stopped` and the page `service-error` come from the real service. As in
  `tests/share.rs`, wrangler takes each port itself (`--port 0
  --inspector-port 0`); only the second start asks for a port, the one of
  the first start. A start fails at once with its log when wrangler stops or
  a socket is in use (`specs/service-start.spec.js`). It
  stops the service in its teardown. These specs use the network of
  `localhost` (`offline: false`), and each page reads with its own
  `CF-Connecting-IP`. One more kind of console line is allowed there: the
  line of the browser about an answer of the service that is not 2xx (for
  a page of an error, only its own status at its own address; for the
  view, only lines that name the address of the API, also the request
  that the test aborts for `no-network`).
- The tests of the button `Share` (`specs/send.spec.js`; D192) run
  against the same local service, from pages of the mode `local` that
  `open --service <origin of the service>` wrote, and from one that names
  a port where nothing listens. The service of the browser tests allows
  1000 `POST` a minute for one sender (`POST_LIMIT`), because the pages
  of the three browsers send from one address of localhost and a page
  cannot set `CF-Connecting-IP`; `tests/share` tests the limit of 5. With
  the refused connection, the console lines of the browser about it are
  allowed. No test clicks `Share` in a page that names the real service
  without a stand-in of `fetch`.
- The tests of the site (`specs/site.spec.js`, `support/site.js`; D180) run
  against the same local service: [Sharing: the shared page](/spec/14e-shared-page.md),
  "Tests", 6. `tests/site.rs` compares the page `Commands` of the guide with
  the help of the program (D183), and checks that each place to install
  says where the program runs (D202). `pictures/make.js` is not a test: it makes
  the pictures of the site again (D182).
- The tool's own `share` (step 20): the global setup runs `share` of the
  release build on the scratch copy of `example-fleet`, with a position,
  against the first service (its two `POST`s come from `127.0.0.1`), and
  starts the service again on the same port, so that the printed link
  opens: `shared.spec.js` checks that it opens at its position with the
  dates of the answer (`14c`, "Tests", 1). Privacy test 3 of `14a` is in
  `tests/share/` (below).

# The CI of the repository of ikarita

The file `.github/workflows/ci.yml` runs on each push to `main` and
`development` and on each pull request. Each action is pinned by its full
commit hash. The workflow can only read the repository
(`permissions: contents: read`), each checkout keeps no credential
(`persist-credentials: false`), and each job stops after 30 minutes. The job
`test` has 45 minutes, and 75 on the Intel Mac: it needs 34 there at its
normal speed, and the machine can be 1.5 times slower. The jobs `browser`
have 45 minutes: WebKit needs 23. The step that installs the browser stops each
try after 5 minutes and tries two times: a download hung for 30 minutes on
2026-12-29. The second try waits, at most 5 minutes, until the `apt-get` of the
first one ended: the limit does not stop it, and it holds the lock of the
packages. The jobs:

| Job | Runner | Steps |
| --- | --- | --- |
| `lint` | Linux x86-64 | `cargo fmt --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo xtask lines`; `cargo xtask name`; `cargo xtask readme`; `cargo xtask mark`; `cargo deny --workspace check`; `cargo package --workspace --exclude ikarita-share-service --exclude xtask --locked --target-dir target/package-check` (each published package builds from its published form, so each `include_str!` path is inside its package; cargo takes the packaged crates for registry crates of the same version, so after a crate changes it reuses their old build in the target folder and their old unpacked source in `$CARGO_HOME/registry/src/`, in a folder named after the path of the target folder; the CI job uses `target/package-check`, because a fresh runner has neither; `cargo xtask ci` removes `target/package-check` before the step and uses a new subfolder `target/package-check/<unix-nanos>` at each run, so that cargo never reuses an old unpacked source, and it does not touch the cargo cache of the person) |
| `test` | Linux x86-64, Linux arm64, macOS arm64, macOS x86-64 | `cargo test --locked`, with the Rust of `rust-toolchain.toml`, the Go of `.go-version` and the git of the runner; on Linux x86-64 also `pipx install pre-commit==4.7.0` and `pipx install lefthook==2.3.3` before the tests (the tests of the real hook managers, D200); on macOS arm64 also `.github/ci/check-install.sh` (the job `install` below, D550) as the last step, so that a failure of the network does not stop the tests; it also runs after a failed test |
| `git-2.31` | Linux x86-64 | builds git 2.31.8 from source (kept in the cache of the job), puts it first on the `PATH`, and runs the tests of the commands, the speed tests, the tests of freshness and history, and the tests of `ikarita-git` (`-p ikarita-git`) |
| `map` | Linux x86-64 | `cargo build --locked --package ikarita`, then `target/debug/ikarita check` with `IKARITA_BASE` as in the CI job file of `11c` (`HEAD^1` for a pull request, `github.event.before` for a push; the checkout has `fetch-depth: 2` for a pull request and `0` for a push): the committed map of the repository of ikarita is the map of its code, checked with the tool of the same commit (D151), and each part that the change touches has a description (D342, D343) |
| `msrv` | Linux x86-64 | `cargo +1.89 build --locked --package ikarita` |
| `service` | Linux x86-64 | the Rust of `rust-toolchain.toml` and the Node.js of `.node-version`; `cargo install worker-build --version 0.9.0 --locked`; `npm ci` in `share-service/`; `cargo test --locked -p ikarita-share-service` (the unit tests, natively); builds the Worker with `worker-build --release`; `cargo test --locked --test share` |
| `browser` | Linux x86-64 (`ubuntu-24.04`, the `ubuntu-latest` of now, pinned as the other jobs) | the Rust of `rust-toolchain.toml`, the Go of `.go-version` and the Node.js of `.node-version`; `cargo build --release --locked`; `cargo install worker-build --version 0.9.0 --locked` and `npm ci` in `share-service/` (the shared page, `14e`); `npm ci` and `npx playwright install --with-deps <browser>` in a step of its own; `npm test` in `tests/browser/` for this browser. There is one job for each of Chromium, Firefox and WebKit, because together they need more than 30 minutes; the project `page-file` runs next to Chromium |
| `install` | Linux x86-64 | `.github/ci/check-install.sh`: the install script of the commit, with the version of the last GitHub Release, installs it in a temporary `HOME` and folder (the binary prints its version; both skills are there), and a run with a changed `SHA256SUMS` stops and installs nothing (30a, D540). The job `test` does the same on macOS arm64 (D550); no other job downloads the archives of a release |
| `view` | Linux x86-64 | `cargo xtask view --check`, for each folder of `share-service/assets/v/` (D84). **With the tag `v<version>`:** the folder has the files of that tag. A changed, extra or missing file fails, and so does a removed folder, in the last commit or in an older one. **With no tag:** the version was never published, so the folder can go. It can stay only when it is the view of this build: exactly the files and the bytes that the task writes, there and in `assets/site/`. The view can so be made again while the release is prepared, before its tag. A clone with no tag fails and says `git fetch --tags`. The checkout has the whole history and the tags (`fetch-depth: 0`, `fetch-tags: true`). `cargo xtask ci` runs the same check |

The job `lint` uses the network for `cargo deny` (the database of
advisories); that is a check of the repository, not a test.

# The release

One version for all things of one release: the crates, the binary, the
skill (its mark), the view (`assets/v/<version>/`), the key
`x-ikarita-version` of a map, and `IKARITA_VERSION` of a CI job file. It
is a version of SemVer 2.0: `MAJOR.MINOR.PATCH` with an optional
`-<pre-release>` and an optional `+<build>`, and the tool compares two
versions by the rules of SemVer 2.0 §11 (D157,
[Freshness: the CI job, the versions and the tests](/spec/11c-freshness-ci.md)).
The first publish is `0.1.0-alpha.1` (D157); the first release is `0.1.0`.

**The release profile** (D248) is in the `Cargo.toml` of the root, so the
binaries of a release, a `cargo install` and the Worker use the same one:
`strip = "symbols"`, and no other change of the defaults of cargo. A panic
still unwinds, because the core catches the panic of a reader (`07a`) and a
stopped parse child loses only its files (`03e`). Measured on macOS
(Apple silicon, 10 cores) with Rust 1.99.1, from an empty target folder,
and `map --dry-run` on the repository of ikarita (the median of 20 runs).
Other programs used the computer too, so the times are approximate:

| Profile | Binary | `.gz` | Build | Processor time of the build | `map` |
| --- | --- | --- | --- | --- | --- |
| the defaults | 14.53 MB | 4.40 MB | 31 s | 242 s | 640 ms |
| **`strip`** | 12.36 MB | 4.02 MB | 31 s | 217 s | 633 ms |
| `strip`, thin LTO | 12.33 MB | 4.06 MB | 29 s | 209 s | 626 ms |
| `strip`, thin LTO, one codegen unit | 10.83 MB | 3.74 MB | 57 s | 237 s | 659 ms |
| `strip`, fat LTO, one codegen unit | 10.20 MB | 3.57 MB | 113 s | 206 s | 575 ms |

Fat LTO saves 0.45 MB of a download, and a person who runs `cargo install`
waits about 4 times longer. So the profile has only `strip`.

The steps, in this order. A step starts only when the step before it
succeeded:

1. **Set the version.** On `development`: set `[workspace.package]
   version` and the exact versions between the crates; update
   `Cargo.lock`; review the pinned actions of the CI job file
   ([Freshness: the CI job, the versions and the tests](/spec/11c-freshness-ci.md)).
2. **Build the view.** `cargo xtask view <version>` writes
   `share-service/assets/v/<version>/` and `assets/site/`. It refuses to
   change a folder of a different version.
3. **Commit, merge and test.** The owner approves the merge into
   `development` and `main`. The CI of that commit of `main` passes, each
   job.
4. **Tag.** The owner pushes the tag `v<version>` on that commit. The
   workflow `.github/workflows/release.yml` starts. Its jobs of steps 6–7
   and of step 8 run in a GitHub environment `release` that the owner
   approves ("The workflow file", below); it holds the one secret
   `CLOUDFLARE_API_TOKEN`. No token of crates.io is stored
   (step 8, D158). The workflow
   starts on a tag `v*`, or by hand (`workflow_dispatch`) on a tag. It has
   one input, `service`: the address of the share service that step 7
   checks, default `https://ikarita.dev`. On a push of a tag, the input
   has its default. The workflow stops when the workflow `ci` has no
   successful run for a push of the commit of the tag (step 3), and
   says why: no run, a run that still runs, or a run that failed. It
   does not wait: the owner runs the release again after the CI passed.
5. **Build the binaries.** For the four targets of
   [The repository of ikarita](/spec/16a-repository.md), with
   `cargo build --release --locked`, on a native runner of each system
   (the Linux targets with musl), with `IKARITA_RELEASE_VERSION=<version>`:
   the binaries are built from the commit, not from the package, so this
   variable makes them release builds (D161,
   [Freshness: the CI job and the versions](/spec/11c-freshness-ci.md),
   "The builds"). On `example-shop` with no map, `ikarita map --dry-run
   --json` of each binary names the action `ci-job-written`, so a binary
   that is not a release build stops the workflow. Each binary runs `ikarita --version`
   and `ikarita map --dry-run` on `example-shop`. Each archive is
   `ikarita-<version>-<target>.tar.gz` with the binary, `LICENSE-MIT`,
   `LICENSE-APACHE` and `README.md`. The workflow writes `SHA256SUMS` and
   a build provenance attestation for each archive. Nothing is public yet.
6. **Deploy the service.** `npx wrangler deploy` from `share-service/`.
7. **Check the service.** `GET <service>/v/<version>/view.html`
   answers `200`, and the bytes of the four files of the view are the
   bytes of the commit. Each file of `assets/site/` that is not a page
   (the style, the script, the fonts, the pictures) has the bytes of the
   commit at `GET <service>/site/<path>`, and each page of the site
   answers `200` (its body is not compared: the service puts in the
   report line), and so do `/install.sh`, `/llms.txt` (30a), `/setup.md` and `/sitemap.xml` (30b). The step tries again for some
   time, because a new deploy needs some seconds to reach each place.
   `GET /v/<v>/view.html` answers `200` for each
   older version in `assets/v/`, so the old links still open. On a
   failure the workflow stops: no tool of this version is published, and
   no person can send a share that the service cannot show (D84).
8. **Publish the crates.** `cargo publish --locked` for each crate of the
   tool, in the order of their dependencies: `ikarita-model`,
   `ikarita-jsonc`, the seven readers, `ikarita-core`, `ikarita-exec`,
   `ikarita-git`, `ikarita-view`, `ikarita-share`, `ikarita`. A crate that
   crates.io does not have yet needs "A new crate" (below) first: before
   the first publish, the job checks that the sparse index has a file for
   each crate, and a crate that it does not have (`404`) stops the job
   with an error that names the crate, `publish-new-crates.sh` and "A new
   crate". So no crate of the release is published before the new crates
   are on crates.io. A crate whose version is already on
   crates.io is skipped, so the step can run again after a failure. A
   version is "already on crates.io" when the sparse index
   `https://index.crates.io/` lists that version in the file of that
   crate. The step publishes with Trusted Publishing (D158): its job has
   `permissions: id-token: write`, and the action
   `rust-lang/crates-io-auth-action`, pinned by its full commit hash,
   changes the OIDC token of GitHub into a short-lived token of
   crates.io, which `cargo publish` gets as `CARGO_REGISTRY_TOKEN`. On
   crates.io, each crate trusts the owner `ikarita-dev`, the repository
   `ikarita`, the workflow `release.yml` and the environment `release`.
   The page of `ikarita` on crates.io is `crates-io.md` (D159,
   [The repository of ikarita](/spec/16a-repository.md)). After it,
   `cargo install ikarita --locked --version <version>` works (D108).
9. **Publish the binaries.** The GitHub Release `v<version>` with the four
   archives, `SHA256SUMS` and the attestations (D108).

The binary is published after the service has its view (steps 6–7 before
8–9), as [The share service](/spec/14b-share-service.md) requires. The
share service of a different operator (D87) deploys the same commit
itself.

## A new crate

Trusted Publishing cannot create a crate. The documentation of crates.io
says: "Your crate must already be published to crates.io (initial publish
requires an API token)" (`https://crates.io/docs/trusted-publishing`). So
a release with a new crate has one more step, between step 7 and step 8.
The run of the workflow waits for the approval of step 8 during it.

`.github/release/publish-new-crates.sh` names the new crates, and each
crate of the tool that they need at the same version. Update its list for
each release with a new crate. It skips a version that is on crates.io,
and step 8 does the same. With no argument it is a dry run.

**The release of the Ruby reader** (27a) is a release with a new crate:
the list is `ikarita-model ikarita-reader-ruby`. Before its tag, the owner
makes the token of step 1 for these two crates; after step 2 the owner
adds the trusted publisher of `ikarita-reader-ruby` (the owner
`ikarita-dev`, the repository `ikarita`, the workflow `release.yml`, the
environment `release`) and adds the other owners of the crates, as for
`ikarita-reader-js`.

**The release of the PHP reader** (31a, `0.1.0-alpha.20`) is such a
release too: the list is `ikarita-model ikarita-jsonc ikarita-reader-php`,
because the reader needs the two other crates at the same version (its
`composer.json` is JSON). The token of step 1 is for these three crates.
The steps for `ikarita-reader-php` are the same.

**The release of the Python reader** (32a, `0.1.0-alpha.23`) is such a
release too: the list is `ikarita-model ikarita-reader-python`, because the
reader needs only the model at the same version. The token of step 1 is for
these two crates. The steps for `ikarita-reader-python` are the same.

**The target folder.** On a computer, `cargo publish` (also with
`--dry-run`) puts the build of the package in `target/debug/ikarita`.
That is a release build (D161), and the next `cargo test` can use it: the
tests of a build from source then fail. So the script uses a new target
folder, and a dry run by hand needs `--target-dir <new folder>`. A runner
of the CI is new for each job, so the workflow does not need this.

1. **Before the tag:** run the dry run. The owner makes a token on
   crates.io with the scopes `publish-new` and `publish-update`, only for
   the crates that the script names, and with the shortest expiry.
2. **After step 7 passed, before the approval of step 8:** on a clean
   checkout of the tag, the owner runs the script with `--publish` and the
   token in `CARGO_REGISTRY_TOKEN`.
3. **Then** the owner adds the trusted publisher of step 8 to each new
   crate, and deletes the token on crates.io.
4. The owner approves step 8. It skips the crates of the script and
   publishes the others. An approval before step 2 does no harm: step 8
   first checks that crates.io has each crate, and stops before its first
   publish when a crate is new. After step 3, run the job again.

The script runs after step 7 and not before the tag, because a version on
crates.io is there forever: a build that fails would need a new commit,
and the published crates would then not be the ones of the tag.

## The version of the site

The site names its version in the install command and in the link of the
binaries (14e). So the site goes live only with the release of the same
version:

- `assets/site/` is written only at step 2, for the version that the
  release publishes. Between two releases it keeps the site of the last
  release, so a change of a source in `site/` is not live before a release.
- Between step 6 and the end of step 9 the site names a version that is
  not published yet. Step 6 must stay first (D84). When step 8 or 9 fails,
  run the release again at once, or deploy the commit of the last release.
- The pages name the version in the address of their style and their
  script (`/site/site.css?v=<version>`, `/site/site.js?v=<version>`,
  D201). These files have one hour of cache, and a release changes the
  address, so a page of a new release never gets the style or the script
  of the release before it from the cache of a browser.
- **Nothing stops a deploy by hand** (`npx wrangler deploy`) of a commit
  after step 2 and before step 8. The check that would stop it, not built
  yet: the `[build]` command of `wrangler.toml` first runs a script that
  reads the version from the licence line of `assets/site/home.html` and
  stops when the index of crates.io does not list it. The job `service` of
  the release gives the script its version in a variable, because there the
  version is not published yet by design.

## The workflow file

How `release.yml` builds the steps 4 to 9 (step 21). Its jobs run in this
order, each only after the one before it succeeded, and each has only
the permissions that it needs (`permissions: {}` at the top):

| Job | Steps | Permissions | Environment `release` |
| --- | --- | --- | --- |
| `prepare` | 4: the ref is the tag `v<version>` of the version of the package `ikarita`; the input `service` is `https://<host>` (lower case, no port, no path); `cargo xtask view --check <version>` (the view of the version and `assets/site/`); the workflow `ci` passed on the commit | `contents: read`, `actions: read` | no |
| `build` | 5: the four binaries and their smoke test, one job for each target | `contents: read` | no |
| `seal` | 5: `SHA256SUMS` and the attestation; it compiles nothing | `contents: read`, `id-token: write`, `attestations: write` | no |
| `service` | 6 and 7 | `contents: read` | yes: the secret `CLOUDFLARE_API_TOKEN` |
| `crates` | 8 | `contents: read`, `id-token: write` | yes: the trusted publisher names it |
| `binaries` | 9 | `contents: write` | no |

- **The approval.** Only the jobs that need the environment use it, so
  the builds, which compile the code of the libraries, never run near
  its secret. The owner approves two times in one run: the deploy of the
  service (after the four smoke tests passed), and the publish of the
  crates (after the check of the service passed). Each is a step that
  cannot be undone.
- **The environment** holds the one secret `CLOUDFLARE_API_TOKEN` and
  two variables, which are not secret: `REPORT_ADDRESS` (for
  `ikarita.dev`: `report@ikarita.dev`, `14f`; empty or not set: no
  report line) and, optional, `CLOUDFLARE_ACCOUNT_ID` (needed only when
  the token can reach more than one account).
- **Step 4.** The two checks of `prepare` are scripts in
  `.github/release/`, which the job runs after its checkout.
  `check-tag.sh` checks the tag, the input `service` and the view, and
  gives the version to the other jobs. `ci-passed.sh` asks the API of
  GitHub (`gh api`, with `GH_TOKEN` = the token of the run, only in its
  step) for the runs of `ci.yml` with `head_sha` = `HEAD` of the
  checkout (the commit of the tag, also for an annotated tag) and the
  event `push`. It passes when one run has the conclusion `success`.
  Else it stops with one `::error::` line: the CI still runs, the CI
  did not pass (with the conclusions), or the CI has no run for a push
  of the commit; each line says to run the release again after the CI
  passed. Only `ikarita-dev/ikarita` (`PUBLISHER`) checks the CI: in a
  fork, the branch of the check of ticket 21 starts no CI, so the step
  prints one `::notice::` line and passes. `actions: read` lets the
  token read the runs.
- **Step 5.** `cargo build --release --locked --package ikarita --target
  <target>`. The Linux jobs install `musl-tools` and build the C code
  with `musl-gcc` (`CC_<target>`), and the smoke test checks that the
  binary is static (`file`). The smoke test copies
  `testdata/examples/example-shop/repo` to a temporary folder, makes it a
  git repository with one commit (an isolated git setting and a fixed
  identity), and checks that `ikarita --version` prints
  `ikarita <version>`, that `map --dry-run --json` has the action
  `ci-job-written` in `map.setup`, and that `map --dry-run` succeeds. The
  archive holds its four files at its top, with no folder. `seal` writes
  `SHA256SUMS` of the four archives and makes one build provenance
  attestation whose subjects are the four archives (from `SHA256SUMS`),
  so each archive has its attestation
  (`gh attestation verify <archive> --repo ikarita-dev/ikarita`); its
  bundle is the file `ikarita-<version>.sigstore.jsonl`.
- **Step 6.** The job builds the Worker (`worker-build --release`)
  before the step that has the token. The step runs
  `npx wrangler deploy --var REPORT_ADDRESS:<variable> --domain <host>`,
  where `<host>` is the host of the input `service`; with a host on
  `workers.dev` there is no `--domain` (a test service, as in the check
  of a fork).
- **Step 7.** The job runs `.github/release/check-service.sh`, which also
  runs on a computer against a local service (`SERVICE` and `VERSION`).
  The four files of the view are fetched and compared byte for byte with
  `share-service/assets/v/<version>/`, and each file of the site that is
  not a page with `share-service/assets/site/`; `/`, `/privacy`,
  `/example` and each page of the guide must answer `200`. One try does
  all of these. The step tries up to 12 times, 10
  seconds apart, because a new deploy can take some seconds to reach
  each place. Then each folder of `assets/v/` answers `200` for its
  `view.html`.
- **Step 8.** Only the repository `ikarita-dev/ikarita` publishes. In
  each other repository (a fork) the job runs `cargo publish --workspace
  --dry-run --locked` in place of step 8, with no token and no
  `crates-io-auth-action`. `cargo publish --workspace` needs cargo 1.90
  or later (cargo 1.89 refuses the flag as unstable); the job uses the
  stable Rust of `rust-toolchain.toml`. The sparse index path of a crate
  name of 4 or more characters is `<first 2>/<next 2>/<name>`; an answer
  that is not `200` or `404` stops the step.
- **Step 9.** `gh release create v<version> --verify-tag`, with
  `--prerelease` for a version with a pre-release part, and the files
  `ikarita-<version>-<target>.tar.gz`, `SHA256SUMS` and
  `ikarita-<version>.sigstore.jsonl`. When the release exists (a run
  again after a failure), the job replaces its files.
- `release.yml` follows the rules of `ci.yml`: each action pinned by its
  full commit hash, `persist-credentials: false`, 30 minutes for each
  job. A value of an input or of the environment reaches a script only
  through a variable of the environment of the step, never inside the
  text of the script.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D59 | The rules of all tests (no network) |
| D68 | The CI of the repository of ikarita |
| D77 | The example repositories |
| D84 | The release (steps 6–7); The CI (`view`) |
| D87 | The release (own service) |
| D105 | The release (the share service before the tool) |
| D108 | The release (crates.io, GitHub Releases, four targets); The CI (`test`) |
| D119 | The CI (`lint`) |
| D157 | The release (the form of a version) |
| D158 | The release (steps 4 and 8: Trusted Publishing) |
| D159 | The release (step 8); The CI (`lint`: `cargo xtask readme`) |
| D161 | The release (step 5); The CI (`lint`: `cargo xtask mark`) |
| D192 | The page (the tests of the button `Share`) |
| D201 | The release (the version of the site: the address of the style and the script) |
| D248 | The release (the release profile) |
| D342, D343 | The CI of the repository of ikarita (the job `map`) |
| D495, D496, D800, D801 | The speed tests |
| D712, D1169 | The page (the speed) |

# Related

- [The repository of ikarita](/spec/16a-repository.md)
- [The build order](/spec/16c-build-order.md)
- [Example repositories](/spec/03b-example-repositories.md)
- [The smaller examples](/spec/03d-small-examples.md)
- [The commands: JSON and messages](/spec/10d-commands-output.md)
- [Freshness: the CI job, the versions and the tests](/spec/11c-freshness-ci.md)
- [The commands: tests](/spec/10e-commands-tests.md)
- [The core: the impact](/spec/07d-core-impact.md)
- [The grounds and the tests](/spec/12g-page-grounds-tests.md)
- [The share service](/spec/14b-share-service.md)
- [Sharing: the lock](/spec/14d-share-lock.md)
- [Sharing: the shared page](/spec/14e-shared-page.md)
- [The skill](/spec/15-skill.md)
