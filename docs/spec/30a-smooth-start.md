---
type: Spec
title: "ikarita spec 30a — the smooth start: the install script, cargo binstall and llms.txt"
description: "How a person or a coding agent goes from nothing to a map with no Rust toolchain and no guess: the order of the ways to install, the install script at https://ikarita.dev/install.sh (its choices, its checks, its messages and its variables), the metadata of cargo binstall, the page https://ikarita.dev/llms.txt for agents, the section of the skill that says how to show the map to a person, the way with an agent (30b), the platforms covered and not covered, and the tests."
tags: [ikarita, spec, install, site, skill]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-26T07:28:46+09:00" }
---

This file specifies the smooth start: a person, or a coding agent for a
person, goes from nothing to a map. The person needs no Rust toolchain
and does not guess a command. The owner accepted the design on
2026-12-23 (D530 to D540).

The purpose (`docs/brief.md`) is that a person understands their own app
again. A person who cannot install the tool, or whose agent writes files
into the repository when the person only wanted to look, never gets the
map. So the first minutes count as much as the map.

# The ways to install, in their order (D530)

Before each way in the terminal comes the way with an agent (D690,
[30b](/spec/30b-agent-install.md)). The guide (`/guide/`, section
`In your terminal`), the home page (section `Install`, `In your terminal`) and the
README (section `Install`) then show the other ways in this order:

1. **The install script**, for macOS and Linux:
   `curl -fsSL https://ikarita.dev/install.sh | sh`. It needs no Rust.
2. **`cargo install ikarita --locked --version <version>`**, under `With
   Rust`: each person with Rust has this command. The text says that it
   builds ikarita in one to two minutes, and that it "needs Rust 1.89 or
   later and a C compiler".
3. **`cargo binstall ikarita@<version>`**, last: the same binary, with no
   build. The text says before the command that cargo-binstall is an extra
   tool of cargo, with a link to its installation. The home page does not
   have this command; it links to the guide.

A command on a page works for each person that its heading names (D711).

Homebrew comes later; it is not in this release. No page of the site
names it, and the README says that there is no formula yet.
Windows stays "Not yet" (D108, D202).

`<version>` is the version of the site. Each version of ikarita is a
pre-release for now, and cargo and cargo-binstall find a pre-release only
by its exact version: `cargo binstall ikarita` with no version stops
with "no version matching requirement '*'" (tested with cargo-binstall
1.31.0). So the pages give the version in both cargo commands.

# The platforms

| Platform | Covered | How |
| --- | --- | --- |
| macOS arm64 | yes | the archive `aarch64-apple-darwin` |
| macOS x86-64 | yes | the archive `x86_64-apple-darwin` |
| Linux arm64 | yes | the archive `aarch64-unknown-linux-musl` (static) |
| Linux x86-64 | yes | the archive `x86_64-unknown-linux-musl` (static) |
| Windows | no | the script stops with a clear error; Windows is after v0 (D108) |
| Homebrew | later | not in this release |
| other systems (FreeBSD, …) and other CPUs | no | the script stops and names `cargo install` |

The Linux binaries are static, so one archive runs on each distribution,
with glibc or musl. A Mac with Apple silicon that runs the shell under
Rosetta reports `x86_64`; the script asks the system
(`sysctl -n sysctl.proc_translated` is `1`) and takes the arm64 archive.

# The install script (D531 to D534)

## Where it is

- The source is `share-service/site/install.sh`. It has the tokens
  `{{NAME}}`, `{{NAME_UPPER}}` and `{{VERSION}}`, as a page of the site.
  `cargo xtask view` writes it with the tokens replaced to
  `share-service/assets/site/install.sh` (`xtask/src/site.rs`).
- The service serves it at `GET /install.sh` and at
  `GET /site/install.sh`, with `Content-Type: text/plain; charset=utf-8`
  and the headers and the cache of a file of the site (14e). `curl` does
  not read the type; a browser shows the script as text, so a person can
  read it before running it.
- It is a POSIX `sh` script, with no `bash` feature. All its work is in
  one function that runs on the last line, so a download that stops in
  the middle runs nothing.

## The version (D531)

- By default the script installs **the version of the site**: the build
  of the site writes the version into the script, as it writes it into
  the install commands of the pages (14e, "The version of the site"). So
  the script asks no API: the GitHub API has a limit of 60 requests an
  hour for each address with no token, and its "latest release" skips a
  pre-release. The site goes live with the release of its version (16b),
  so the default is always a released version, except between step 6
  and the end of step 9 of a release (below).
- `IKARITA_VERSION=<version>` installs that version. A leading `v` is
  removed. A version is 1 to 64 characters of `0-9`, `A-Z`, `a-z`, `.`,
  `+` and `-`; else the script stops.

## The steps

1. **The tools.** The script stops when `curl` is not found:
   `ikarita install: curl is not installed. Install curl, then run this again.`
   It also needs `tar`, `uname`, `mktemp` and `sha256sum` or
   `shasum`; each is on macOS and on the usual Linux images.
2. **The system and the CPU** (`uname -s`, `uname -m`):
   `Darwin` gives `apple-darwin`, `Linux` gives `unknown-linux-musl`;
   `x86_64` and `amd64` give `x86_64`, `arm64` and `aarch64` give
   `aarch64`. Each other value stops the script with an error that names
   the system and the CPU, says where ikarita runs, and gives the
   `cargo install` command with its needs. For `MINGW*`, `MSYS*`,
   `CYGWIN*` and `Windows_NT` the error says
   `Windows is not supported yet.`
3. **The folder.** `IKARITA_INSTALL_DIR` when it is set and not empty,
   else `$HOME/.local/bin`. With no `HOME` and no
   `IKARITA_INSTALL_DIR`, the script stops.
4. **The download.** Into a new temporary folder (removed at the end, also
   on an error): `ikarita-<version>-<target>.tar.gz` and `SHA256SUMS`
   from `https://github.com/ikarita-dev/ikarita/releases/download/v<version>/`,
   with `curl --proto '=https' --tlsv1.2 -fsSL --retry 3`. A failure stops
   the script with the address, and says that the release
   `v<version>` may not exist or may not be published yet, with the link
   of the releases.
5. **The checksum** (D532). The line of the archive in `SHA256SUMS`
   gives the expected SHA-256. The script computes the SHA-256 of the
   archive with `sha256sum`, else `shasum -a 256`. With no line, with
   neither tool, or with a different sum, the script stops and **installs
   nothing**: `ikarita install: the checksum of <archive> is wrong. Nothing was installed.`
6. **The binary.** The script takes `ikarita` out of the archive (its top
   level: the archive holds `ikarita`, the two licences and the README),
   writes it to a temporary file in the folder, sets mode 755 and renames
   it to `<folder>/ikarita`. A rename replaces an older binary in one
   step, also while it runs. Then `<folder>/ikarita --version` must
   print `ikarita <version>`; else the script stops.
7. **The skill** (D534). Unless `IKARITA_NO_SKILL` is set and not empty,
   the script runs `<folder>/ikarita skill` (15): it installs the skill
   in `~/.claude/skills/ikarita/` when `~/.claude` is a folder, and in
   `~/.agents/skills/ikarita/`. The script prints each folder that now
   has the skill of this version. A failure of this step (a foreign
   `SKILL.md`, no access, no `HOME`) is a warning with the error of the
   tool and the command to run later: the binary stays, and the exit code
   stays 0.
8. **The `PATH`** (D533). When the folder is not in `PATH`, the script
   prints the line to add and the file that a new terminal window reads,
   and changes no file (D699): for zsh `~/.zshrc` (in `ZDOTDIR` when it is
   set); for bash on Linux `~/.bashrc`; for bash on macOS, where a new
   window is a login shell, the first of `~/.bash_profile`, `~/.bash_login`
   and `~/.profile` that is there, else `~/.bash_profile`; for fish the
   command `fish_add_path`; for another shell `~/.profile`. When another `ikarita` comes first in `PATH`, it says
   which one.
9. **The end.** The script prints, with the real folders (a folder in
   the home folder starts with `~`):

```text
Installed ikarita 0.1.0-alpha.17 in ~/.local/bin
Installed the ikarita skill for your coding agents:
  ~/.claude/skills/ikarita/   (Claude Code)
  ~/.agents/skills/ikarita/   (Codex and other agents)
Try it: start a new session of your agent in a repository and ask:
  "Open the ikarita map of this repository and give me a link I can copy."
```

With `IKARITA_NO_SKILL`, the second part is the line
`Did not install the skill (IKARITA_NO_SKILL is set). Run "ikarita skill" to install it.`

Each message of the script starts with `ikarita install: ` and goes to
standard error, except the lines of the end, which go to standard
output. The exit code is 0 when the binary is installed, else 1.

## What it does not do

- It never uses `sudo`, and never writes outside the folder, the
  temporary folder and the folders of the skill.
- It never changes a shell profile.
- It does not check the attestation of the build (it would need `gh`).
  The guide shows `gh attestation verify` for a person who wants to check
  the signed provenance of an archive by hand.

## The gap of a release

Between step 6 (the deploy of the site) and the end of step 9 (the
GitHub Release) of a release (16b), the script names a version whose
archives are not published yet. The download fails with the message of
step 4. The gap is some minutes; when step 8 or 9 fails, 16b already
says to run the release again at once, or to deploy the commit of the
last release.

# cargo binstall (D535)

The `Cargo.toml` of the crate `ikarita` has:

```toml
[package.metadata.binstall]
pkg-url = "{ repo }/releases/download/v{ version }/{ name }-{ version }-{ target }{ archive-suffix }"
pkg-fmt = "tgz"
bin-dir = "{ bin }{ binary-ext }"
disabled-strategies = ["quick-install"]

[package.metadata.binstall.overrides.x86_64-unknown-linux-gnu]
pkg-url = "{ repo }/releases/download/v{ version }/{ name }-{ version }-x86_64-unknown-linux-musl{ archive-suffix }"

[package.metadata.binstall.overrides.aarch64-unknown-linux-gnu]
pkg-url = "{ repo }/releases/download/v{ version }/{ name }-{ version }-aarch64-unknown-linux-musl{ archive-suffix }"
```

- The binary is at the top level of the archive, so `bin-dir` is the
  name of the binary.
- A Linux with glibc (the targets `x86_64-unknown-linux-gnu` and
  `aarch64-unknown-linux-gnu`) gets the static `musl` archive by the two
  overrides; it does not depend on a fallback of cargo-binstall.
- Tested with cargo-binstall 1.31.0, `--manifest-path` on this checkout
  and the archives of `0.1.0-alpha.16`: each of the four targets and the
  two `gnu` targets downloads the right archive at the first address, and
  the binary runs.
- `quick-install` is off: it takes binaries that a third party built.
  When no archive fits, cargo-binstall falls back to a build from source,
  as `cargo install`.
- The metadata is in the published crate, so it works from the next
  release. The archives of the releases before it already match one of
  the default addresses of cargo-binstall.

# The page for agents: /llms.txt (D536)

`GET /llms.txt` (and `/site/llms.txt`) serves
`share-service/site/llms.txt`, with the tokens replaced, as
`text/plain; charset=utf-8`. It is short plain text for an agent that a
person sends to the site. It says:

- what ikarita is: a CLI tool that draws a map of the parts of a
  repository, which answers the four questions of the brief;
- the install line, with `IKARITA_VERSION`, `IKARITA_INSTALL_DIR` and
  `IKARITA_NO_SKILL`, and the cargo commands;
- the commands that an agent uses: `ikarita open`,
  `ikarita share --days 7 --json`, `ikarita map`, `ikarita check`,
  `ikarita skill`;
- the rules of "Show the map to the person" (below), in short form, with
  the reason: `open` and `share` make the map themselves, and
  `ikarita map` writes it into the repository (D551);
- at the top, that `setup.md` is the way to install ikarita for a person
  (D695), and at the end the links to it, to the guide and to the repository.

# The skill: "Show the map to the person" (D537)

The skill (15) gets the section `Show the map to the person`:

- The person is at this computer: run `ikarita open`. It opens the map in
  the browser. With no terminal it writes the page and opens it, except
  in CI (10c, "The browser").
- The person wants a link to copy, is somewhere else, or the agent runs
  in the cloud: also run `ikarita share --days 7 --json` and write its
  `link` in the reply.
- Never run `ikarita map` when the person only wants to see the map:
  `map` writes `docs/ikarita/`, the git hooks, the CI file and
  `AGENTS.md`. `open` and `share` need no map, and they change no file
  of the working tree (`open` keeps the time of the last look inside the
  folder `.git`, 13a).
- Give the link only to the person who asked: each person with the
  complete link can open the map until it stops.

The description of the header also names the trigger: the person asks to
see or to share the map of a repository. The line "`ikarita open` and
`ikarita template` open a browser, for a person" becomes "`ikarita
template` opens a browser, for a person" (`0.1.0-alpha.19` removed that
command, D590). The limit of the text goes
from 100 to 115 lines (15, 10e).

# The way with an agent (D690 to D698)

The first way to install is the agent of the person: it reads
`https://ikarita.dev/setup.md` and follows it. The runbook, the line to
paste and its places on the site are in
[The install by an agent](/spec/30b-agent-install.md). That file replaces
the prompt of D538 and D551, which named `llms.txt` and the commands.

`open` and `share` make the map themselves, from the code. They change no
file of the working folder: `open` keeps the time of the last look and the
cache of the compared map inside the folder `.git` (13a), its page is in the
cache folder of the user (10c), and `share` keeps the record of its links
in the data folder of the user (14c). In a repository that already has
`docs/ikarita/`, both also install the hooks and the merge driver, inside
`.git`, when they are missing, as `map` and `check` do, but not in CI
(11b); `llms.txt`, `setup.md` and the guide say it.

# The service (D539)

- The routes `GET /install.sh` and `GET /llms.txt` serve the files of the
  site of these names, as `/robots.txt` does; `/site/` serves the type
  `text/plain; charset=utf-8` for the extensions `.sh` and `.txt`.
- Step 7 of the release (16b, `.github/release/check-service.sh`) checks
  each file of the site that is not a page at `/site/<path>`, so it
  checks `install.sh` and `llms.txt`; it also checks that
  `/install.sh` and `/llms.txt` answer `200`.

# Tests (D540)

1. **The choices of the script, with no network** (`tests/install.rs`,
   in `cargo test` on the four runners of the job `test`). The test runs
   the script of the source with the tokens replaced, a test version, and
   a `PATH` that holds only links to the tools that the script needs, a
   fake `uname` and a fake `curl` that copies files of a temporary folder
   of the test (archives with a fake `ikarita` inside, and their
   `SHA256SUMS`). It checks: each of the four systems and CPUs and the
   address of its archive; `amd64` and `arm64` on Linux; Windows,
   FreeBSD and `i686` stop with their error and name `cargo install`;
   a wrong checksum stops and installs nothing; a missing archive stops
   with the address; no `curl`; `IKARITA_VERSION` with a `v`; a bad
   version; `IKARITA_INSTALL_DIR`; no `HOME`; the line of `PATH` only
   when the folder is not in `PATH`, with its file for zsh, bash on macOS,
   bash on Linux and fish, under `sh` and `dash`; `IKARITA_NO_SKILL` runs no
   `ikarita skill`; a failed skill step keeps the binary and exits 0; the
   lines of the end name the folders of the skill.
2. **The script against a published release** (`.github/ci/check-install.sh`:
   the job `install` of `ci.yml` on Linux x86-64, and the last step of the
   job `test` on macOS arm64, D550): the script of the source,
   with the version of the last GitHub Release (`gh release list`), in a
   temporary `HOME` and folder. The binary prints its version, and both
   skills are installed. A second run with a `curl` that changes
   `SHA256SUMS` must stop with the error of the checksum and install
   nothing. The check needs the network; it is the only test of the
   repository that downloads the archives. On macOS it has no job of its
   own, so that a run of CI needs one macOS runner less. It is the last
   step there: a failure of the network does not stop the tests, and a
   failed test does not stop the check.
3. **cargo binstall**: by hand before a release, with
   `cargo binstall --manifest-path . ikarita@<version> --dry-run` (the
   metadata of the checkout and the archives of a published release).
4. **The site** (14e, "Tests", 6, in Chromium, Firefox and WebKit): the
   routes `/install.sh` and `/llms.txt` and their type; `Copy` of each
   install command; the order of the ways; no sideways scroll, nothing
   cut, and the contrast of AA. The way with an agent has its own tests
   (30b).
5. **The service** (`share-service/src/site_tests.rs`): the two routes and
   their type.
6. **The skill** (10e, "The tests of the skill"): the new command span
   `ikarita share --days 7 --json` parses; the text has at most 115
   lines.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D530, D711 | The ways to install, in their order; The platforms |
| D531 | The install script: The version; The gap of a release |
| D532 | The install script: The steps (5) |
| D533, D699 | The install script: The steps (3, 8); What it does not do |
| D534 | The install script: The steps (7) |
| D535 | cargo binstall |
| D536 | The page for agents: /llms.txt |
| D537 | The skill: "Show the map to the person" |
| D538 | The way with an agent (changed by D691) |
| D539 | The service |
| D540, D550 | Tests |
| D551 | The way with an agent (changed by D691); The page for agents: /llms.txt |

# Related

- [The shared page and the pages of the service](/spec/14e-shared-page.md)
- [The install by an agent](/spec/30b-agent-install.md)
- [The skill](/spec/15-skill.md)
- [The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
