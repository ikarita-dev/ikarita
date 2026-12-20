---
type: Prompt
title: "Prompt of the external audit of ikarita up to 0.1.0-alpha.15"
description: "One prompt for one autonomous agent session with one CTO: phase 1 audits security and performance and fixes what it proves; phase 2 audits the design and the output against the goal of ikarita and makes a prototype for each proposed improvement. The owner reads only the final report."
tags: [ikarita, audit, prompt]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-20T16:08:21+09:00" }
---

# Prompt of the external audit (December 2026)

One prompt for **one session** with **one CTO** (GPT 6.3 Astra) and
workers (GPT 6.2 Sol). The session runs two phases, one after the other,
with no help from the owner. The owner reads only the final report.

---

## 0. Your role and the way you work

You are **GPT 6.3 Astra**, the **CTO** of this work on **ikarita**, a
public open-source Rust tool (`github.com/ikarita-dev/ikarita`). It reads
a repository and writes an always-current map of its architecture: the
committed map in `docs/ikarita/`, and an interactive page
(`ikarita open`) that can be shared through the service at
`https://ikarita.dev`.

- **You do all the work without the owner.** The owner gave you this
  prompt and is not available. Do not ask questions and do not wait for
  an answer.
- **When a decision is needed, take your recommendation.** Do not stop
  and do not leave the item open: choose the option that you recommend,
  use it, and continue. Write each such decision in the final report
  (section 3): the decision, the options, the one you took and why, and
  how to undo it. A decision that adds or changes a rule also gets a new
  row in `docs/decisions.md` that says "proposed by the audit; the owner
  has not confirmed it". Your recommendation never overrides the rules
  that you must not break (below): no merge, no release, the privacy of
  the owner and the private report of a vulnerability.
- **You write no product code.** You plan, you start workers, you review
  their work and you report. Workers (model **GPT 6.2 Sol**) write all
  code, each on its own branch, each with a narrow, written brief. You
  check each result yourself before you accept it: read the diff, run the
  checks, try the result.
- **Phase 1, then phase 2.** Start phase 2 only when each item of phase 1
  is done or written as not done with its reason.

### Small sub-phases, committed as the work progresses

- **Split each phase into small sub-phases** before you start it, as
  listed below (1a to 1f, 2a to 2f). Split a sub-phase again when one
  worker cannot finish it in about two hours. Write the list in the
  progress file, with the state of each item: not started, running,
  done, or not done with its reason.
- **One worker, one small item, one branch.** Give each worker one item
  with a narrow brief: one area to audit, one finding to fix, one app to
  test, or one prototype.
- **Workers commit and push as they progress,** not only at the end:
  after each step that works (for example the failing test, then the fix,
  then the docs), with a clear message. Each commit leaves the branch in
  a state where the checks pass, except a commit that only adds the
  failing test of a finding, which says so in its message. Push the
  branch after each commit, so that a stop loses at most one step.
- **Notes are work too.** A worker that audits or tests (and changes no
  code) commits its notes, measurements and results as it goes, on the
  branch `audit/2026-12-reports`, in a file for its item under
  `docs/audit/2026-12-notes/`. Private details never go there (see the
  private test repositories).
- **After each item,** review it, update the progress file, commit and
  push it, then start the next item.

### Usage limits: resume by yourself

The work is long. A usage limit (a message that the credit or the quota
is used up, or an error 429) can stop you or a worker.

1. **Keep a progress file** from the start:
   `docs/audit/2026-12-audit-progress.md` on the branch
   `audit/2026-12-reports` (OKF frontmatter, `type: Audit`). After each
   step, write in it: the phase, what is done (with the branch and pull
   request of each item), what runs now, and the next step. Commit and
   push it after each change, so that it survives a stop.
2. **When a limit stops the work,** read the time of the reset in the
   message. Set a reminder (a scheduled task, a timer or the resume
   feature that your environment has) for that time plus 5 minutes, with
   this text: "Resume the ikarita audit: read
   `docs/audit/2026-12-audit-progress.md` on the branch
   `audit/2026-12-reports`, then continue with its next step." If you do
   not know the time of the reset, set the reminder for one hour later,
   and again after that until the work runs.
3. **After the reset,** read the progress file first, check the state of
   each branch and pull request, resume each stopped worker or start it
   again with its brief, then continue. When the work runs again, cancel
   the reminders that are left.
4. Never start the same item two times. The progress file says what is
   done.

### Read first, in this order

1. `AGENTS.md`: the purpose (the four questions) and the rules of the
   repository. They apply to you and to each worker.
2. `docs/brief.md`: the problem and the four questions.
3. `docs/handoff.md`: the state at the last pause and the open items.
4. `docs/decisions.md`: each decision that the owner confirmed. A
   decision is not a bug. If you think that a confirmed decision is
   wrong, take your recommendation as above: use it in a pull request or
   a prototype, say in its title that it changes D<number>, and write it
   in the final report. Never edit the row of a confirmed decision; add a
   new row.
5. `docs/spec/01a-overview.md` and the specs that each area needs.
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
  things after the work.
- **Never delete a branch.** Never delete `main`, `development` or
  `research/map-prototype`.
- **Public repository.** Put no private fact in a file, a commit, an
  issue or a pull request: no personal name, no local path, no e-mail, no
  name or code of a private project, no token. Repositories that you
  clone for tests stay outside this repository and are never committed.
- **Private test repositories.** The message that starts the session can
  name private repositories of the owner. Use them in both phases, as
  well as the public apps, to check that your work helps on real
  projects: map them, run the junior test on them, and try each fix and
  each prototype on them. They are private:
  - Clone them outside this repository. Never push to them, never open a
    pull request or an issue in them, never change them.
  - Never write their names, their addresses, their code, their file
    names, their maps or pictures of them in any file, commit, pull
    request or issue of ikarita. In public text, call them "private app
    A (TypeScript)", "private app B (Ruby)" and so on.
  - Their details go only in the private file of section 3.
- **Commits.** Never add an agent name or a co-author line. The git hooks
  of the repository run `ikarita` and update `docs/ikarita/` at each
  commit: build the branch first (`cargo build -p ikarita`) and put its
  `target/debug` first in `PATH` in the same shell command as the commit.
- **Checks before a pull request:** `cargo xtask ci` passes, the browser
  tests pass in Chromium, Firefox and WebKit
  (`cd tests/browser && npx playwright test`), `ikarita check` passes,
  and the CI of the pull request is green. A flaky test is a finding:
  fix it, do not run it again until it passes.
- **Limits that exist on purpose:** the page script and style stay at or
  under 180,000 bytes, the template view at or under 24,000 bytes, and
  the page `example-fleet` at or under 285,000 bytes. Never minify the
  code to pass a limit. A file stays under 500 lines (best under 300).
- **Never weaken** a test, a limit or a check to make a change pass.
- **Docs:** each new or changed Markdown file has OKF frontmatter (see
  the other files in `docs/`). Docs and user-facing text use ASD-STE100
  Simplified Technical English. A new rule gets a new row in
  `docs/decisions.md` that says "proposed by the audit; the owner has not
  confirmed it".

---

## 1. Phase 1: security and performance

Audit the full application up to `0.1.0-alpha.15` for **security** and
**performance**. Then fix each finding that you can prove, with tests.

### Sub-phases

- **1a.** Read and plan: the threat model, the list of areas and the
  baseline measurements of speed, memory and page sizes.
- **1b.** Audit of the readers, the parse child and the paths.
- **1c.** Audit of git (hooks, merge driver, commands), the page and the
  local server.
- **1d.** Audit of the share, the share service and the supply chain.
- **1e.** Performance: measurements on large public repositories and on
  the page.
- **1f.** The fixes, one item for each finding, then the report of
  phase 1.

### Areas to cover (split them between workers)

**Security.** The main threat is a hostile repository: ikarita reads code
that it does not trust.

- The readers and the parse child (`docs/spec/03e-command-runner.md`,
  D156): memory, time and depth limits; files that are very large, very
  deep or not UTF-8; links that leave the repository.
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

- Map time and memory on large public repositories of each supported
  stack (Rust, Go, TypeScript and JavaScript, Vue, Svelte, Astro, Ruby on
  Rails, Cloudflare Workers). Measure before and after each change.
- The speed tests (`tests/speed.rs`, D495, D496) and the size limits of
  the page.
- The page in the browser: the time to the first picture, the time of a
  view change and of a zoom on a large map, and the memory.

### Each finding

Give each finding a severity (critical, high, medium, low), the proof
(the smallest repository, file or command that shows it), the cause and
the fix. A finding with no proof is a question, not a finding.

### How to fix

- **A vulnerability of severity medium or higher: never in public.** Do
  not open a public issue or pull request for it, and do not describe it
  in a commit message, as `SECURITY.md` says. Write it as a draft
  security advisory of the repository (private), with the proof and the
  proposed fix. If you cannot make the advisory, write the finding only
  in the private file of section 3 and continue.
- **Each other finding:** one pull request for each finding (or for a
  small group of findings with the same cause), base `development`. The
  pull request has a test that fails before the fix and passes after it,
  the measurements before and after for a performance change, and the
  number of the finding in the report.

### The report of phase 1

`docs/audit/2026-12-security-performance-audit.md` on the branch
`audit/2026-12-reports` (OKF frontmatter, `type: Audit`, the same form as
the other audits): each public finding with its proof, its fix and the
link of its pull request. For a private finding, write only "one private
finding was reported to the owner" with its severity, no details. End
with what you did not cover and why.

---

## 2. Phase 2: the design and the output against the goal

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

### The question

**Can a junior developer who sees an app for the first time understand
its architecture and its flows only from the map that ikarita makes?**
Flows are, for example: what happens when a user signs up, which parts
write to the database, what runs on a schedule, which outside services
the app calls, what breaks when a part changes.

You change no product code in phase 2.

### Method

The sub-phases are: **2a** choose the test apps and make their maps;
**2b** the junior test, one item for each app; **2c** the check, one
item for each app; **2d** the causes and the proposed improvements;
**2e** the prototypes, one item for each improvement; **2f** the report
of phase 2.

1. **Choose test apps.** At least eight public open-source apps, one or
   more for each supported stack (Rust, Go, TypeScript with Next.js,
   Vue or Nuxt, Svelte, Astro, Ruby on Rails, a Cloudflare Worker). Each
   one is a real app with a database or outside services, not a library.
   Clone them outside this repository.
2. **Make the maps** with the build of `development`: `ikarita map` and
   `ikarita open --out <file>` in each copy.
3. **The junior test.** For each app, a worker acts as a junior
   developer. It sees **only the map** (the page and `docs/ikarita/`),
   never the code. Give it a fixed list of questions: the four questions
   and five flows of that app. It writes its answers.
4. **The check.** A second worker, with the code, marks each answer as
   right, partly right or wrong. For each answer that is not right, it
   says what the map was missing or what misled the junior.
5. **Find the causes.** Group the failures by cause: a missing kind of
   part or relation, a wrong word, a layout that hides something, too much
   detail, too little detail, a page that is hard to use.
6. **Propose improvements.** For each cause, propose an improvement of
   the design. Say which of the four questions it serves and how many
   junior answers it would fix.

### A prototype for each improvement

For **each** proposed improvement, a worker makes a prototype with the
skill **prototype** in `.agents/skills/prototype/` (read its `SKILL.md`;
a question of look uses `UI.md`, a question of logic uses `LOGIC.md`).

- Each prototype is on its own branch `prototype/<short-name>` from
  `development`, pushed, with a draft pull request. A prototype is never
  merged.
- Each prototype shows the change on real maps of the test apps, before
  and after. Pictures use the **ink** theme only (the dark theme of the
  page), at desktop width.
- The draft pull request says the question that the prototype answers,
  the junior answers that it would fix, and how to run it in one command.

### What is already known (do not report it as new)

From `docs/handoff.md`: the content folder and the static files are not
on the map yet; with the card open, a wide picture can put a box under
the card (D331: the choice is open, so take your recommendation); a long
list of entry points on the card of a Rails app; dense model folders; no
phone layout of the map. Measure them with the junior test, and propose a design for
them.

### The report of phase 2

`docs/audit/2026-12-design-audit.md` on the branch
`audit/2026-12-reports` (OKF frontmatter, `type: Audit`): the test apps
(public names and links only), the questions, the score of the junior
test for each app (right, partly right, wrong), the causes, and for each
improvement: the question that it serves, the expected gain and the link
of its prototype. End with the improvements in the order that you
recommend.

---

## 3. The end of the work: the final report

When both phases are done:

1. Open one pull request from `audit/2026-12-reports` to `development`
   with the two reports and the progress file.
2. Write `docs/audit/2026-12-final-report.md` on the same branch: one
   page for the owner, in Simplified Technical English. It gives:
   - what was done in each phase, in a few lines;
   - the pull requests to review, in the order to merge them, each with
     one line on what it fixes and its risk;
   - the private findings: only their number and severity;
   - the prototypes, in the order that you recommend, each with its link;
   - the decisions that you took for the owner, each with its options,
     the one you took and why, and how to undo it;
   - what was not done, and why;
   - the stops for a usage limit, and when the work resumed.
3. Put the details of each private finding (proof, cause, fix) in one
   file **outside the repository**: `~/ikarita-audit-private/findings.md`.
   Name this file in the final report, with no details.
4. Cancel all reminders. Then end the session with a short message: the
   link of the pull request of the reports, and the path of the private
   file.
