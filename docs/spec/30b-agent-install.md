---
type: Spec
title: "ikarita spec 30b — the install by an agent: setup.md and its place on the site"
description: "The first way to install and to use ikarita: the person pastes one line into a coding agent, and the agent reads https://ikarita.dev/setup.md. The rules and the steps of that runbook, the line, its places on the home page, in the guide and in the README, how a robot finds the pages for agents, the routes and the tests."
tags: [ikarita, spec, install, agent, site]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T00:30:08+09:00" }
---

This file specifies the install by an agent. Most software engineers work
with a coding agent, so the agent can do the install. The person must see
this way first, and must know what the agent will do before they paste
anything. The owner chose the design on 2026-12-24 from a prototype with
three variants (D690).

The purpose (`docs/brief.md`): a person understands their own app again. The
agent ends with the map open and a few sentences about what is on it, so the
first minutes give an answer to "What is the architecture now?".

# The line to paste (D691)

```text
Read https://ikarita.dev/setup.md and follow it.
```

It is the part `parts/prompt.html`, with a `Copy` button. It is short, so
that a person can read all of it. What the older prompt said (D538, D551) is
in `setup.md`.

# The runbook: /setup.md (D692, D693, D694)

The source is `share-service/site/setup.md`, with the tokens `{{NAME}}`,
`{{NAME_UPPER}}` and `{{VERSION}}`. It has at most 120 lines. It says to the
agent:

- **Who the person is.** A software engineer. The language of the person
  wins over the language of the page.
- **The rules.** Show the list and stop; install and change nothing before
  the person says yes. No `sudo` and no password. Only the install script
  (30a). No setting but the `PATH` line of the script, and only when the list
  had it. In a repository no change, no map and no commit, unless the person
  asks. `ikarita share` only after a yes, because it sends a locked map.
  Report each failure. Delete a saved copy of the page.
- **Step 1, look.** The commands of the step change nothing: the system and
  the CPU, git, what a new terminal finds, the version, the skill, the
  repository with its languages, and `docs/ikarita/`.
- **Step 2, the list.** One fixed shape with the headings `ALREADY HERE`,
  `I INSTALL WHEN YOU SAY YES`, `I CHANGE`, `THEN I OPEN THE MAP` and
  `I DO NOT`. Then the agent stops. With nothing to install and nothing to
  change, it says so and opens the map.
- **Step 3, install.** The script, the check of `--version`, and the `PATH`
  line. An older ikarita is updated in the folder where it is.
- **Step 4, open the map.** `ikarita open --json`, which never waits, also
  when the agent gives the command a terminal (23b). Then two or three
  sentences about the map, only from `ikarita map --dry-run --json`. In the
  cloud there is no browser, so the agent offers the link.
- **Step 5, one question with two offers** (D694): a link for a colleague
  that stops after 7 days, and the map in the repository, with what
  `ikarita map` writes. The agent does nothing without an answer.
- **The report**, with no empty heading, and **what to do when it fails**:
  Windows and other systems, an old git, no network, a wrong checksum, a
  warning of the skill, an error of `open`.

The languages are in two places of step 1 only: the bullet `Languages`, and
the line that looks for a manifest. A release that adds a language
changes them, and no other text of the page.

Covered: macOS and Linux, and each agent that can read an address and run a
command. The page names Claude Code and Codex as examples and needs none of
them. Not covered: Windows (D108), and an agent that cannot run commands.

# The places

## The home page (D690)

- **The hero.** The owner chose these words, so that nobody thinks that the tool
  needs an LLM: `ikarita itself uses no LLM. It reads your code and draws the
  map.` stands below the lede, with nothing about descriptions beside it. The
  hero has no button (D943). The green button `Install` of the bar, on each width,
  goes to the line to copy. `GitHub` is in the bar on a wide window, and in the
  footer on each width.
- **Install.** The title, with the platforms on its line: they are true for the
  two ways. Then `With your agent`: the line with `Copy`, and below it `Nothing
  is installed or changed until you say yes.`; `What your agent will do` in
  four steps (it looks first; it shows a list and stops; it installs after your
  yes; it opens the map); what it never does (no `sudo`, no password, no change
  in your code, nothing sent unless you ask for a link); the links to `setup.md`
  and `install.sh`. Then `In your terminal`: the needs and the commands of 30a.
  The two titles have the same form, and are the same on the site, in the guide
  and in the README (D943). The address `#by-hand` stays, for the links that
  exist.

The block is clear by its place, with no decoration (D499). The line is as high as a
button (44 px), with a small `Copy` inside it (D928). On a phone it has two lines, and the
address never breaks.

## The guide

The guide is for an engineer who has never seen ikarita. The seven short pages
come first: `Start`, one page for each of the four questions of the brief, `Share with
your team` and `Use it with your agent`. The details are in the reference, below them in
the menu. All short pages use the same public app.

- **Start** has at most 500 visible words. `Install` has the switch `With your agent` |
  `In your terminal`; the agent part is open, and has the words of the home page
  (`parts/agent-steps.html`). An address such as `/guide/#terminal` opens its part, and
  the arrow keys move between the two. With no JavaScript, both parts show, the agent
  first. Then `Your map`, `Understand one change` (a click first), and the table of the
  frameworks.
- Each other short page has at most 400 words and a picture. A click on a picture opens
  the complete window.
- **Agents and JSON** (reference) has the example of the list, exactly the list of
  `setup.md`, and what the agent does at each step.
- **Use it with your agent** says what to ask. Its old anchor `#prompt` stays.
- Each old address of the guide, with the part after `#`, still finds its text.
  `read-the-map` is a page of links, because a browser never sends the part after `#`.

## The words about an LLM

The install by an agent must not look like a need of the tool. So two
sentences are the same in each place: `ikarita itself uses no LLM. It reads
your code and draws the map.` They are near the top of `README.md` and
`crates-io.md`, in the hero of the home page under the promise, on the guide
page Start, in `llms.txt` and in `setup.md`. The owner chose the words, and
nothing about agents or descriptions stands beside them.

## README.md, crates-io.md and llms.txt (D695)

`README.md` shows the line and the promise before the ways by hand.
`llms.txt` names `setup.md` at its top and stays the reference of the
commands.

# How a robot finds the pages (D696)

By a check on 2026-12-24, most crawlers do not ask for `/llms.txt` by
themselves. llmstxt.org (v2.1) recommends link relations. So:

- the head of each page has
  `<link rel="describedby" type="text/plain" href="/llms.txt">`;
- each page of the site and `/setup.md` have the header
  `Link: </llms.txt>; rel="describedby"; type="text/plain"`. An error page
  has only the element, and a shared map has none of the two;
- `/sitemap.xml` has the home page, the privacy page and the pages of the
  guide, made from the list of the guide (`xtask/src/site.rs`);
- `/robots.txt` names the sitemap. The paths that it disallows stay;
- the footer has `For agents`: `setup.md` and `llms.txt`.

# The service (D697)

`GET /setup.md` (and `/site/setup.md`) answers with
`text/markdown; charset=utf-8`, and `GET /sitemap.xml` with
`application/xml; charset=utf-8`, with the headers and the cache of a file
of the site (14e). Chromium, Firefox and WebKit show the markdown as text.
Step 7 of the release checks both (16b).

# Tests (D698)

1. `tests/agent_setup.rs`: each command and option of `setup.md` is in the
   help of the program; each variable is in the install script; the list of
   `Agents and JSON` is the list of `setup.md`; the agent comes first on the home
   page, on `Start` and in the README.
2. `xtask/src/site/tests.rs`: the version, no token and at most 120 lines in
   `setup.md`; the sitemap has each page; `robots.txt` names it; each page
   has the link to `llms.txt`.
3. `share-service/src/site_tests.rs`: the routes, their types and the header
   `Link`.
4. `tests/browser/specs/site-agent.spec.js`, in the three engines: the line
   is the same in each place; its place and its size; `Copy` moves nothing,
   also when it fails; the address and the list do not break at 360 and
   390 px; the page works without JavaScript; the ways of D696.
5. By hand, when `setup.md` changes: an agent follows it from the look to the
   report, in a temporary `HOME` and a temporary repository.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D690 | The places |
| D691 | The line to paste |
| D692, D693, D694 | The runbook |
| D695 | README.md, crates-io.md and llms.txt |
| D696 | How a robot finds the pages |
| D697 | The service |
| D698 | Tests |

# Related

- [The smooth start](/spec/30a-smooth-start.md)
- [The shared page and the pages of the service](/spec/14e-shared-page.md)
- [The skill](/spec/15-skill.md)
- [The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md)
