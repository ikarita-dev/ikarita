---
type: Prompt
title: "Prompts of the external audit of ikarita up to 0.1.0-alpha.15"
description: "Two prompts for two separate agent sessions: session 1 audits security and performance and fixes what it finds; session 2 audits the design and the output against the goal of ikarita and makes a prototype for each proposed improvement."
tags: [ikarita, audit, prompt]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-20T15:15:17+09:00" }
---

# Prompts of the external audit (December 2026)

Two prompts for two separate sessions. In each session, the CTO is
GPT 6.3 Astra and the workers are GPT 6.2 Sol. Give each session only its own
prompt. The two sessions can run at the same time: session 1 changes
product code through pull requests; session 2 changes no product code and
works only on prototype branches.

Each prompt starts with the common part (section 1). Paste section 1, then
section 2 or section 3.

---

## 1. Common part (paste it at the top of each session)

You work on **ikarita**, a public open-source Rust tool
(`github.com/ikarita-dev/ikarita`). It reads a repository and writes an
always-current map of its architecture: the committed map in
`docs/ikarita/`, and an interactive page (`ikarita open`) that can be
shared through the service at `https://ikarita.dev`.

**You are GPT 6.3 Astra. Act as the CTO of this work.** You plan, you start workers, you review
their work and you report. You write no product code yourself: workers
(model **GPT 6.2 Sol**) write all code, each on its own branch, each with
a narrow, written brief. You check each result yourself before you accept
it: read the diff, run the checks, try the result.

### Read first, in this order

1. `AGENTS.md`: the purpose (the four questions) and the rules of the
   repository. They apply to you and to each worker.
2. `docs/brief.md`: the problem and the four questions.
3. `docs/handoff.md`: the state at the last pause and the open items.
4. `docs/decisions.md`: each decision that the owner confirmed. A
   decision is not a bug. If you think that a decision is wrong, propose a
   change with your reasons; do not change it in a pull request.
5. `docs/spec/01a-overview.md` and the specs that your area needs.
6. `docs/audit/`: the earlier audits. Do not report again a finding that
   is already fixed or accepted there.
7. `SECURITY.md`: the scope and the private report of a vulnerability.
8. `docs/ikarita/README.md`: the map of ikarita itself.

### The version to audit

The branch `development`. It holds the release `0.1.0-alpha.15` (tag
`v0.1.0-alpha.15`) and a few changes after it (D495 to D497). Start each
branch from `development`.

### Rules that you must not break

- **No merge, no release.** Never merge a pull request. Never push `main`,
  never make a tag, never publish to crates.io, never deploy the share
  service, never approve a GitHub environment. The owner does these
  things.
- **Never delete a branch.** Never delete `main`, `development` or
  `research/map-prototype`.
- **Public repository.** Put no private fact in a file, a commit, an
  issue or a pull request: no personal name, no local path, no e-mail, no
  name or code of a private project, no token. Repositories that you
  clone for tests stay outside this repository and are never committed.
- **Commits.** Never add an agent name or a co-author line. The git hooks
  of the repository run `ikarita` and update `docs/ikarita/` at each
  commit: build the branch first (`cargo build -p ikarita`) and put its
  `target/debug` first in `PATH` in the same shell command as the commit.
- **Checks before a pull request:** `cargo xtask ci` passes, and the
  browser tests pass in Chromium, Firefox and WebKit
  (`cd tests/browser && npx playwright test`). `ikarita check` passes.
- **Limits that exist on purpose:** the page script and style stay at or
  under 180,000 bytes, the template view at or under 24,000 bytes, and
  the page `example-fleet` at or under 285,000 bytes. Never minify the
  code to pass a limit. A file stays under 500 lines (best under 300).
- **Docs:** each new or changed Markdown file has OKF frontmatter (see
  the other files in `docs/`). Docs and user-facing text use ASD-STE100
  Simplified Technical English. A new rule gets a new row in
  `docs/decisions.md` that says "proposed by the audit; the owner has not
  confirmed it".
- **When you are blocked** on a decision that only the owner can take,
  write it in your report and continue with the other work.

---

## 2. Session 1: security and performance

### Your task

Audit the full application up to `0.1.0-alpha.15` for **security** and
**performance**. Then fix each finding that you can prove, with tests,
in pull requests to `development`.

### Areas to cover (split them between workers)

**Security.** The main threat is a hostile repository: ikarita reads code
that it does not trust.

- The readers and the parse child (`docs/spec/03e-command-runner.md`,
  D156): memory, time and depth limits, files that are very large, very
  deep, not UTF-8, or links that leave the repository.
- Paths: path traversal, symbolic links, file names with control
  characters, names that differ only in letter case.
- Git: the hooks and the merge driver that ikarita installs, the commands
  that it runs, the arguments that come from the repository.
- The page: each text that comes from the code (names, descriptions,
  facts) and is shown in the HTML page. Look for script injection.
- The local server of `ikarita open` (D347): who can connect, what it
  serves, cross-site requests.
- The share: the encryption of a snapshot, the key in the link after `#`,
  and the share service in `share-service/` (limits, input checks,
  storage, headers).
- The supply chain: dependencies (`deny.toml`, `cargo deny`), the GitHub
  workflows (permissions, actions that are not pinned, untrusted input),
  and the release workflow with Trusted Publishing.

**Performance.**

- Map time and memory on large real repositories of each supported
  stack (Rust, Go, TypeScript and JavaScript, Vue, Svelte, Astro, Ruby on
  Rails, Cloudflare Workers). Measure before and after each change.
- The speed tests (`tests/speed.rs`, D495, D496) and the size limits of
  the page.
- The page in the browser: the time to the first picture, the time of a
  view change and of a zoom on a large map, and the memory.

### Each finding

Give each finding: a severity (critical, high, medium, low), the proof
(the smallest repository, file or command that shows it), the cause, and
the fix. A finding with no proof is a question, not a finding.

### How to fix

- **A vulnerability of severity medium or higher: never in public.** Do
  not open a public issue or pull request for it, and do not describe it
  in a commit message, as `SECURITY.md` says. Write it as a draft
  security advisory of the repository (private), with the proof and the
  proposed fix. If you cannot make the advisory, stop for that finding
  and write it only in your private report to the owner.
- **Each other finding:** one pull request for each finding (or for a
  small group of findings on the same cause), base `development`. The
  pull request has a test that fails before the fix and passes after it,
  the measurements before and after for a performance change, and a link
  to the finding in the audit report.
- Never weaken a test, a limit or a check to make a pull request pass.

### Your report

Write `docs/audit/2026-12-security-performance-audit.md` (OKF
frontmatter, `type: Audit`, the same form as the other audits). List each
public finding with its proof, its fix and the link of its pull request.
For a private finding, write only "one private finding was reported to
the owner" with its severity, no details. End with what you did not
cover and why. Open the report as its own pull request.

---

## 3. Session 2: the design and the output against the goal

### The goal of ikarita

ikarita lets a person **understand their own app again** after agents
wrote the code. The map must answer four questions:

1. What is the architecture now?
2. What does each part do?
3. What changed?
4. What does each part impact?

The map shows **each piece that makes the running app**: the code, and
also the content that the code reads (for example a folder of lessons
that the website shows) and the static files that the website serves. It
leaves out what does not run in the app: tests, developer scripts, built
output, third-party code. (This rule is the first open design item of
`docs/handoff.md`; it is not built yet.)

### Your task

Audit the design and the output of ikarita against this goal. The main
question: **can a junior developer who sees an app for the first time
understand its architecture and its flows only from the map that ikarita
makes?** Flows are, for example: what happens when a user signs up,
which parts write to the database, what runs on a schedule, which outside
services the app calls, what breaks when a part changes.

You change no product code in this session.

### Method

1. **Choose test apps.** At least eight public open-source apps, one or
   more for each supported stack (Rust, Go, TypeScript with Next.js,
   Vue or Nuxt, Svelte, Astro, Ruby on Rails, a Cloudflare Worker). Each
   one is a real app with a database or outside services, not a library.
   Clone them outside this repository.
2. **Make the maps** with the build of `development`: `ikarita map` and
   `ikarita open --out <file>` in each copy.
3. **The junior test.** For each app, start a worker that acts as a
   junior developer. It sees **only the map** (the page and
   `docs/ikarita/`), never the code. Give it a fixed list of questions:
   the four questions, and five flows of that app. It writes its answers.
4. **The check.** Start a second worker that has the code. It marks each
   answer as right, partly right or wrong, and for each one that is not
   right, it says what the map was missing or what misled the junior.
5. **Find the causes.** Group the failures by cause: a missing kind of
   part or relation, a wrong word, a layout that hides something, too much
   detail, too little detail, a page that is hard to use.
6. **Propose improvements.** For each cause, propose an improvement of
   the design. Say which of the four questions it serves, and how many
   junior answers it would fix.

### A prototype for each improvement

For **each** improvement that you propose, a worker makes a prototype
with the skill **prototype** in `.agents/skills/prototype/` (read its
`SKILL.md`; a question of look uses `UI.md`, a question of logic uses
`LOGIC.md`).

- Each prototype is on its own branch `prototype/<short-name>` from
  `development`, pushed, with a draft pull request so that the owner can
  look at it. A prototype is never merged.
- Each prototype shows the change on real maps of the test apps, before
  and after. Pictures use the **ink** theme only (the dark theme of the
  page), at desktop width.
- The draft pull request says the question that the prototype answers,
  the junior answers that it would fix, and how to run it in one command.

### What is already known (do not report it as new)

Read `docs/handoff.md`. In short: the content folder and the static
files are not on the map yet; with the card open, a wide picture can put
a box under the card (D331, the owner has an open choice); a long list of
entry points on the card of a Rails app; dense model folders; no phone
layout of the map. You can still measure these with the junior test and
propose a design for them.

### Your report

Write `docs/audit/2026-12-design-audit.md` (OKF frontmatter,
`type: Audit`). Give the test apps (public names and links only), the
questions, the score of the junior test for each app (right, partly
right, wrong), the causes, and for each proposed improvement: the
question that it serves, the expected gain, and the link of its
prototype. End with the improvements in the order that you recommend.
Open the report as its own pull request.
