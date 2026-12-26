---
type: Spec
title: "ikarita spec — description templates: the command, the view, ikarita.toml and the words before and after"
description: "What 0.1.0-alpha.10 adds so that agents write the missing descriptions: the settings file ikarita.toml, the command ikarita template, the template view of the page, the proposed part, the templates by language, the words of the terminal, the hook, CI, AGENTS.md and the skill before and after a template, the file comment after the imports, and the last line of map. The first of two files on 0.1.0-alpha.10."
tags: [ikarita, spec, alpha-10]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T23:53:30+09:00" }
---

This file is the first of two files on `0.1.0-alpha.10`. The owner accepted
the design on 2026-12-18 (the plan and the pictures of the prototype
`templates-proto-2`, kept outside the repository). [23b](/spec/23b-local-server.md)
says how the page saves the choice. The rows D346 to D360 and D391 to D395 are in [the decisions](/decisions.md).

The reason: in `0.1.0-alpha.9`, CI fails on a changed part with no
description (D342). A repository with many such parts (for example, 224 of
290) can then not change code before an agent writes text that nobody
asked for, in a form that nobody chose. In `0.1.0-alpha.10` the person
first chooses the form once. Until then, nothing blocks.

# What no longer holds

**`0.1.0-alpha.19` removed the choice of a template** (the owner,
2026-12-23; D590). Each description goes into the description file
([29a](/spec/29a-description-file.md)). This file stays as the record of
`0.1.0-alpha.10` to `0.1.0-alpha.18`:

| Section | State |
| --- | --- |
| The settings file `ikarita.toml` | changed: the one key is `required` (D594); the tool never writes the file; `template` and `custom` give one note |
| The templates by language, Custom | removed (D590) |
| The command `ikarita template`, The proposed part | removed (D590); the command only prints an error for one release |
| The template view of the page | removed (D590); a served page has `Edit` in each card ([29c](/spec/29c-description-file-page.md)) |
| The words of the terminal, the hook and CI | replaced by [10b](/spec/10b-commands-map-check.md) (D519, D594) |
| AGENTS.md and the skill | replaced by one text ([10b](/spec/10b-commands-map-check.md), [15](/spec/15-skill.md)) (D590, D591) |
| The file comment after the imports | **holds** (D356) |
| The last line of `ikarita map` | **holds** (D357) |
| The data | changed: no template and no proposed part in the snapshot (D592, [14a](/spec/14a-sharing.md)) |

# The settings file `ikarita.toml`

**(D346)** `ikarita.toml` at the root of the repository (the
root of git) is the first settings file of ikarita. It changes D57 ("no
configuration file"). ikarita never needs it: with no file, each command
works as before a template. In `0.1.0-alpha.10` it has one table:

```toml
# Settings of ikarita for this repository.
[descriptions]
template = "doc"
```

- `template` is `doc`, `plain` or `custom`.
- With `custom`, the key `custom` holds the text (a TOML multi-line
  string), with the rules of "Custom" below.
- The tool reads it with `toml_edit` (already a dependency of three
  readers). It writes it so that each other line and comment of the file
  stays as it is: it changes only the keys of `[descriptions]`.
- A key that this version does not know is left as it is, with the note
  `settings-key-unknown` (a newer tool may write it). A bad value of
  `template`, or a `custom` text that breaks its rules, is the error
  `settings-bad` with the line, for each command that reads the file; the
  map is not written.
- The file is part of the code: a change of it is a change like any
  other, and the hook and CI read the version of the working folder (the
  hook) or of the checked-out commit (CI).

# The templates by language

**(D352)** A template is a choice of the comment form for the
languages where a person can choose. Rust and Go have one doc comment
that their own tools read, so they keep it with each template.

| Template | JavaScript and TypeScript file | Rust module, binary (D366) or crate | Go package |
| --- | --- | --- | --- |
| Doc comment | `/**` + ` * @file {description}` + ` */` | `//! {description}` | `// Package <name> {description}` |
| Plain comment | `// {description}`, a run of lines | `//! {description}` | `// Package <name> {description}` |
| Custom | the text of `custom` | `//! {description}` | `// Package <name> {description}` |

- A repository with no JavaScript or TypeScript part (only Rust, Go,
  Wrangler) shows one choice, **Doc comment**, with the form of its
  language in the row, and Save. The choice still matters: it turns on
  the rule of CI.
- The words in the card and in the section never name a language that
  the repository does not have.

## Custom

**(D353)** The text of `custom`:

1. holds `{description}` exactly once;
2. is a comment of JavaScript: it starts with `/*` and ends with `*/`
   (and has no other `*/`), or each line starts with `//`;
3. has at most 12 lines and 600 bytes;
4. has `{description}` before each line that starts with `@` (D393), so
   that the reader can find the description before the tags.

The page checks the rules while the person types; Save is off while a rule
fails, and one quiet line under the field names the first rule that fails.

**The reader removes the fixed text of the template.** When the file
comment of a JavaScript or TypeScript file matches the custom template,
the description is only the text at the place of `{description}`: the
text before it on its line (for example `Summary: `) and each line of the
template with no `{description}` (for example ` * Team: web`) are not
part of it. So the box says `Request-scoped session accessors…`, as the
accepted picture shows, not `Summary: Request-scoped…`. A file comment
that does not match the template is read as before (19b).

# The command `ikarita template`

**(D358)**

- **In a terminal** (stdin and stdout are terminals, no `--json`): it
  makes the map of now as `open` does, starts the local server
  ([23b](/spec/23b-local-server.md)) and opens the browser on the template
  view, with the proposed part selected in the tree and its card open. It
  prints two lines and waits:

  ```
  Opened the description templates of shop in the browser: http://127.0.0.1:4317/?template
  Stop with Ctrl+C.
  ```

  When the browser cannot be opened, the first line is `The browser
  could not be opened. Open the description templates of shop at:
  <address>`. When the server cannot start, the command fails with the
  error code `server-failed` (D393).

- **After a choice**, it opens the same view with the saved template
  picked; Save is off until the choice changes.
- **With a name**, for agents and scripts: `ikarita template doc`,
  `ikarita template plain`, `ikarita template custom --text '<text>'`.
  It writes `ikarita.toml` with no question and prints
  `Saved the description template Doc comment in ikarita.toml. Commit it with your next change.`
  With `--json`, the result has `template`, `file` and `changed`. When
  the file has that template already, it prints `The description
  template is already Doc comment (ikarita.toml).` A choice that is not
  `custom` removes the key `custom`. A `--text` that breaks a rule of
  Custom is a usage error (exit 2) that names the rule (D393).
- **With no name and no terminal** (an agent): no server. It prints the
  state and exits 0: `Description template: Doc comment (ikarita.toml).`
  or `No description template yet. A person chooses it with: ikarita template`.
  An agent never chooses the template by itself (the skill says so).

## The proposed part

**(D351)** The view opens on one real part, so the person sees
the preview on their own code at once:

1. Take each file part (a JavaScript or TypeScript file, a Rust module in
   its own file, a Go package) with no description yet.
2. Leave out a barrel: a file whose code, after its comments, is only
   `export … from` lines.
3. Take the one that the most other parts use: the count of distinct
   parts with a relation to it. A tie goes to the first stable name.
4. With no such part, take the first part with no description by stable
   name; with none at all, the view opens with no part and no preview of a
   file (the box only).

The JavaScript and TypeScript files come first when the repository has
any, because there the choice matters. The tool computes it (Rust) and
writes its stable name in the snapshot; the page does not compute it.

Note: with the reader change of "The file comment after the imports",
a file with a comment right after its imports gets its description, so a
repository can get another proposed part. The test report names it.

# The template view of the page

The pictures of the prototype are the reference for each item.

- **The stage is empty**: no picture of the map behind the section. The
  tree, the top bar and the bottom bar stay. The `×` of the section closes
  the view, and the map of the position comes back.
- **The section** sits directly left of the card, with the normal gap of
  10 px; no large empty gap at 1440, 1920 or 2560 px.
- **The section has**: the title `Choose a description template`; one
  green line `Agents will add this comment at the top of each file they
  change.`; the templates of the repository (three, or one, above); the
  button `Save`. Nothing else.
- **Each pick updates the card at once**: the label `Preview: <template>`,
  the box as it will show on the map, and `Top of <path>`: the added lines
  in green (`+1`, `+2`, …), then the first lines of the real file
  ([23b](/spec/23b-local-server.md), "The top of a file"). The text of
  `{description}` in the preview is the description of the part when it
  has one, else the quiet words `What this file does, in one sentence.`
- **A folder or app card** (D395) shows the preview on the first file
  inside it, in the order of the paths, that has no description; with
  none, on its index file; with no index file, the box only.
- **Custom** shows a text field and, under it, the first rule that the
  text breaks (D353, D393): `Write {description} exactly one time.`,
  `Write a comment: start with /* and end with */, or start each line
  with //.`, `Use at most 12 lines and 600 bytes.`, `Put {description}
  before each line that starts with @.` Save is off while a rule is
  broken.
- **Save** writes `ikarita.toml` through the local server. Then the
  section says `✓ Saved in ikarita.toml. Commit it with your next
  change.`, and a reload of the page keeps the choice (D394). When the
  server does not answer, it says `The map server stopped. Run ikarita
  template again to save.` and Save stays.
- **Only a served page has the template view** (D391, D392). A shared
  map, the page of `open --out` and the page of `open` with no terminal
  have no view, no `! No template` button and no button on the card
  ("Before a template" and "After a template: no colour" below).
- **On a phone** (width under 700 px, D395): the section takes the place
  and the width of the card, above the card, and the page scrolls to it.
  The page has a minimum width of 1 040 px, so the width of the screen
  is not the width of the page. The 390 px picture is part of the test
  report.

## Before a template

- The bottom bar shows the count in orange (as today) and, in a served
  page, the button `! No template`, which opens the view on the proposed
  part.
- A card with no description says `No description yet.` In a
  served page it has one button: `Choose a description template`. It
  opens the view on the part of that card (not the proposed part). A
  page with no server has no button (D392).

## After a template: no colour

**(D354, the page)**

- No orange anywhere: the count of the bottom bar is normal bar text, and
  `! No template` is gone.
- In a served page, a quiet chip `✓ Doc comment` (tooltip `Description
  template: Doc comment. Click to change it.`) in the bottom bar opens
  the view. A page with no server has no chip (D392).
- The card of a part with no description says `No description yet.` in normal text, then, in quiet text: `Your agent will add the
  description, using your template, the next time it changes this file.`
  No button. The large card has the same two lines.
- The boxes keep `no description yet`, in quiet grey italic.

# The words of the terminal, the hook and CI

**(D354, the terminal; it changes D341 and the default of D342)**
Before a template, the terminal only counts and names one command;
nothing blocks. After a template, each line names the file.

| Where | Before a template | After a template |
| --- | --- | --- |
| `ikarita map` | `224 of 290 parts have no description. To let agents write them, run: ikarita template` | `224 of 290 parts have no description.` (the line of alpha.9) |
| hook, commit passes | `ikarita: 1 changed part has no description. To let agents write it, run: ikarita template` | `ikarita: no description: src/orders/reminders.ts. Write it at the top of the file, as ikarita.toml says.` |
| `ikarita check` in CI | `warning: 1 changed part has no description. To let agents write it, run: ikarita template` (exit 0) | `error: no description: src/orders/reminders.ts. Write it at the top of the file, as ikarita.toml says.` (exit 1) |
| `ikarita open` in a terminal | `Opened the map of shop in the browser: http://127.0.0.1:4317/map/<secret>` and `The page can save the descriptions that you edit. Stop with Ctrl+C.` | the same |

- Each line before a template is shorter than 100 columns. It does not
  start with `ikarita: no description:`, so an agent does not act on it.
- After a template, a Rust or Go part keeps the comment rule of its
  language in the line (D341): `write a //! comment at the top of the
  file.` A Rust module written inside a file says `at the top of the
  module`.
- The rest of D341 and D342 stays: at most 20 lines, which parts count,
  the base, and `--descriptions warn` / `IKARITA_DESCRIPTIONS=warn`, which
  still makes the rule a warning after a template.
- **An alpha.9 user goes back to warnings until they choose.** The CI job
  file of alpha.9 needs no change for this: the tool reads `ikarita.toml`.
  The first comment line of the job file says that the rule fails only
  after a template is chosen; an unchanged job file of alpha.9 gets the
  new text at the raise, as D343 says for older files.
- **The repository of ikarita** commits `ikarita.toml` with `template =
  "doc"`, so its own CI keeps the rule (D342).

# AGENTS.md and the skill

**(D355; it changes D340 and D344)**

- **Before a template**, the block of `AGENTS.md` and the skill tell
  agents: read the map before you change code; do not add description
  comments that nobody asked for; when the person asks about the missing
  descriptions, tell them to run `ikarita template`. An agent never
  chooses the template.
- **After a template**, they tell agents: for each file that you change
  and that has no description, write it at the top of the file, in the
  template of `ikarita.toml`; the first sentence says what the part does
  for the app.
- The block changes with the state, so `map` and the hook write it again
  when `ikarita.toml` changes (the rules of D340 for the write stay). The
  skill holds both cases; it stays at most 100 lines.

# Also in `0.1.0-alpha.10`

## The file comment after the imports

**(D356; it changes 19b, "Descriptions")** The JavaScript and
TypeScript reader also takes, when the file has no file comment before
its code, the first comment that comes right after the last `import`
(only empty lines between). It is the file comment when an empty line
or nothing comes after it, or when it has a tag of step 3 of 19b: the
same test as at the top of the file (D396; it amends D356). The first
rule also took two lines of text; on a real repository, this took
comments that explain the next declaration (`// Reuse the connection
pool across dev hot-reloads; …` directly above `const globalForDb = …`)
as the description of the file. A wrong description is worse than "No
description yet."

**A section divider is never the file comment** (D396), at the top or
after the imports: a comment whose first line of text, without the
markers, starts with two or more of `─ ━ - = * # ~ _` (for example
`// ── Clients ─────`, `// ===== Helpers =====`, `/* ----- */`).

**An `export … from` line counts as an `import`** in step 3 of 19b. So a
barrel with a comment at its top gets that comment
(for example a `db/schema/index.ts` that only re-exports its tables).

This answers the open point "Does a `//` block at the top count with the
Plain comment template?": a run of `//` lines already counts with each
template (19b); `db/schema/index.ts` had none only because an
`export … from` came right after the comment.

## The last line of `ikarita map`

**(D357)** The last line names every file that the command
wrote and that the person commits: `.github/workflows/ikarita.yml` is in
it also when only its version line changed (two real repositories showed
the bug). A test covers the raise of the version.

# The data

- **The snapshot** gets `descriptions: { template, custom, proposed }`
  (`template` is `null` before a template) and the flag `served` of the
  page. Its version becomes 7; the views of older versions do not change
  (D84).
- **The map data and the committed map** do not change their format. A
  committed map changes only by the descriptions that the new reader rule
  finds.

# Open points for the owner

1. The words `What this file does, in one sentence.` for a file with no
   description in the preview (the prototype showed a real sentence).
2. Closed by D396: the rule "two lines of text" for a comment after the
   imports took comments of the next declaration on a real repository,
   so it is removed.

# Related

- [The local server](/spec/23b-local-server.md)
- [The JavaScript reader: inside an App](/spec/19b-js-inside.md)
- [The commands: map and check](/spec/10b-commands-map-check.md)
- [Freshness: CI](/spec/11c-freshness-ci.md)
- [The skill](/spec/15-skill.md)
- [The interactive page: the card](/spec/12e-page-card.md)
