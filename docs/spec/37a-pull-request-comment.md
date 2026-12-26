---
type: Spec
title: "ikarita spec 37a — a comment in the pull request"
description: "A draft. One comment in a pull request says what changed and which addresses can break, for a person who never installed ikarita. The content and its order, the limits, why there is no picture, how to turn it on, the link to the shared map with its own yes, a pull request from a fork, the escaping of the text, other hosts, what the tool cannot give today, the tests and the steps of the work."
tags: [ikarita, spec, change, pull-request, ci]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T00:10:00+09:00" }
---

An engineer who never installed ikarita opens a pull request that an agent
wrote. In 30 seconds this person must know **what changed and what it can
break** (questions 3 and 4 of the [brief](/brief.md)). The view Change
([36a](/spec/36a-where-and-why.md), [36b](/spec/36b-address-before-after.md))
gives this answer only to a person who runs ikarita.

The owner said yes to the feature on 2026-12-26. The form below is a proposal:
the owner has not confirmed the decisions D1040 to D1051. Nothing is built.

# What the person reads

**(D1040)** The comment has only facts of the map, in this order. No language
model writes a word of it.

1. **The first sentence**: `3 parts changed. Up to 2 of 181 addresses can break.`
2. **The changed parts**, with the first sentence of their description below the
   name, and how many addresses use each one. The most used part is first.
3. **New and lost addresses**: `New address: /v1/entries/{entryID}/share
   (DELETE, POST)` and `ikarita no longer finds the address …`. It never says
   "gone" (D962).
4. **What an address does now** (36b), for example `POST /loans: It can now write
   notices.` At most 4 lines are open.
5. **The addresses to check.** At most 6 are open.
6. **One small line**: how many changed parts have no description, the commit
   that ikarita read, `with no AI`, and `A list can miss an address.`

**(D1041) "Can break" and "Up to … can break" are different.** Where the map
compares functions (36b), the number counts the addresses that run a changed
function: `6 of 44 addresses can break`. In the other frameworks the map knows only
that an address uses a changed file. The number is then too high, so the sentence
says `Up to`.

**(D1042) The order of the addresses to check:**

1. the ones that run a changed function, or that use another table, service or page;
2. then the ones that use the most changed files;
3. then by name.

With more than 7 addresses, the title is `Check these addresses first.` and the next
sentence gives the reason: `They run a function that changed.` or `They use the
most changed files.` The other addresses are in a closed `<details>`. The
approximate ones (D956) have a closed row of their own:
`Perhaps 12 more: the code does not say it for sure`.

**(D1043) What does not count:**

- A file that only lists the addresses (`config/routes.rb`, a file with only
  `mux.Handle` lines) does not make each address "changed". Its effect is in "new"
  and "no longer finds". In a real change of lobsters this file alone
  gave 177 of 178 addresses.
- A part with no changed file. The map can mark one because a fact about it
  changed, for example its number of addresses.
- Tests and documents. A pull request with only these gets no comment.

**(D1044) The comment says when it does not know.** It never says "nothing can
break".

| What the map knows | The first sentence |
| --- | --- |
| It does not read the addresses of this framework | `2 parts changed. ikarita does not know what this can break.` and `The map does not know the addresses for this framework yet.` |
| The app uses a router library that the map does not read | the same first sentence, and `It does not read the addresses of utoipa-axum yet: many addresses of this app can be missing.` |
| It read the addresses and found none | `2 parts changed. ikarita found no address that uses the change.` |
| It could not read a file | the sentence of D1013, with the file and the line |

With such a library and some addresses found, the second sentence stays, and
the number is `at least`.

**(D1045) The limits.** At most 25 lines are open: 6 parts, 4 differences, 6
addresses. When only one row is over the limit, it shows. A closed list has at
most 200 names, then `+N more`. The whole text has at most 60 000 characters;
GitHub refuses more than 65 536. A small change has a small comment: 9
lines in the first example.

## The examples

These are real changes of public repositories. The numbers are from the page data of
`0.1.0-alpha.41`. A script outside this repository put them into the form of this spec.

| Example | Change | First sentence | Open lines |
| --- | --- | --- | --- |
| Small, Rails | lobsters `5da42d7`, 5 files | 3 parts changed. Up to 2 of 181 addresses can break. | 9 |
| Usual, Go | miniflux `24a9a31`, 9 files | 4 parts changed. Up to 50 of 158 addresses can break. | 16 |
| Large, Rails | lobsters `4db13e6`, 32 files | 16 parts changed. Up to 151 of 178 addresses can break. | 19 |
| Functions, Rust | docs.rs `120306b`, 1 file | 1 part changed. 6 of 44 addresses can break. | 12 |
| Not known, Rust | crates.io `3965bae`, 2 files | 1 part changed. ikarita does not know what this can break. | 5 |

The small one, complete:

```markdown
**3 parts changed. Up to 2 of 181 addresses can break.**

| Changed part | Addresses that use it |
| --- | ---: |
| `app/models/search.rb` | 2 |
| `app/models/search_parser.rb` | 2 |
| `app/views/search/index.html.erb` | 2 |

**Check these addresses**

- `/search`
- `/search/:q`

<sub>3 of 3 changed parts have no description. ikarita read the code of 5da42d7, with no AI. A list can miss an address.</sub>
```

# No picture

**(D1046)** The comment has no picture and no Mermaid graph. The first three examples
were drawn with both forms:

- With 3 parts and 2 addresses, the graph has 6 lines that all say the same
  thing. It repeats the two lists below it.
- With 6 parts and 6 addresses, about 30 lines cross. No person can
  follow one. The comment is more than two times as high (1 565 pixels, not 701), and the
  answer is below the graph.
- The number beside each part answers the question faster: `story.rb` 114,
  `mod_note.rb` 22.

The picture of ikarita is good because it has fixed places and a person can
click. A picture in a comment has neither.

# How to turn it on

**(D1047)** The comment is off. One line turns it on:

```text
ikarita comment --on
```

It writes `.github/workflows/ikarita-comment.yml`, says what the file does, and asks
no question. The person commits the file. To turn it off, delete the file.
ikarita never overwrites a file that a person changed.

```yaml
on: pull_request
permissions:
  contents: read
  pull-requests: write
concurrency:
  group: ikarita-comment-${{ github.event.pull_request.number }}
  cancel-in-progress: true
jobs:
  comment:
    runs-on: ubuntu-24.04
    timeout-minutes: 10
    steps:
      - uses: actions/checkout@<commit>
        with: { fetch-depth: 2, persist-credentials: false }
      - uses: ikarita-dev/ikarita/comment@<commit>
```

- The checkout is the merge of the pull request. Its first parent is the base, so
  2 commits are enough.
- There is no `contents: write`, no key and no secret.
- **(D1048)** `ikarita comment` only prints. The small action sends the text with `gh`,
  which the runners of GitHub have. So the program that reads the code of the pull
  request never has the token, and D84 stays: only `share` and `unshare` use the network.
- The action takes one released version of ikarita and checks its SHA-256. It runs no
  code of the repository.

## One comment, updated in place

**(D1049)**

1. The first line is a hidden mark. The action edits only a comment that starts with
   this mark **and** whose author is the account of its token
   (`github-actions[bot]`). A person can copy the mark: that comment stays as it is.
2. Just before it writes, the action asks for the head of the pull request. When
   the head is not the commit that ikarita read, it writes nothing: a newer run
   comes.
3. When the text is the same, it writes nothing.
4. When a later push takes the change away, the comment says
   `No part of the app changed.`
5. An error of ikarita never makes the check red. The reason is in the job summary.

## The link to the map

**(D1050)** The link is **not in the first release**. A shared map sends a
locked copy to ikarita.dev, and the key is in the link. Each person who can read the pull
request can then open the map: in a public repository this is everyone. It
needs its own yes, `ikarita comment --on --link`, which prints this fact and writes
one more line in the file.

Two problems must have an answer first:

- Each push makes a new shared map, and the runner forgets the key that deletes it.
  The map then stays until its last day. The proposal is `--days 7`.
- An old comment has a link that no longer opens. The line must say the last
  day of the map.

# A pull request from a fork

**(D1051)** The token of a fork can only read, so the action cannot write a comment. It
writes the same text to the job summary (`$GITHUB_STEP_SUMMARY`). A person
finds it with a click on the check. The same is true for Dependabot, and when the
settings of an organization forbid the write.

ikarita never uses `pull_request_target`: this event gives a token that can write
to a job that reads the code of a stranger. `ikarita comment --on` never writes it, and
the action stops when it finds this event.

# The text of the repository

A name, a description or an address can have any sign. An attacker can choose it.

- **A name, a path, an address** is code. The fence has one more backtick than the
  longest run in the text. A `|` in a table has a `\`.
- **A description**: a word with `@`, `#`, `://` or `www.` at its start becomes code, so it calls
  no person and makes no link. An HTML entity for `@` is not enough: GitHub can look for
  names after it makes the HTML. `&`, `<` and `>` become entities. The other signs of
  Markdown get a `\`.
- Line ends become one space. Control signs and signs that turn the direction of the text go
  away.
- A description that is only an address of the web does not show. A sentence stops
  after 140 characters.
- The commit message, the title and the branch are not in the comment. The action
  gives values to its script only through the environment, never inside the script.

# Other hosts

`ikarita comment --since <revision>` prints the Markdown on the standard output, and
`--json` gives the same facts. Each CI can post it.

| | Covered | Not covered |
| --- | --- | --- |
| GitHub.com | the file, the comment, the job summary | |
| GitHub Enterprise Server | the text | the action is not tested there |
| GitLab, Forgejo, Gitea | the text, with tables and `<details>` | no file, no update in place; nothing is tested yet |
| Bitbucket, Azure DevOps | the text | `<details>` can show as text; nothing is tested |

For a host that does not show `<details>`, `--short` leaves out the closed
lists and says their numbers.

# What the tool cannot give today

| Gap | Effect on the comment |
| --- | --- |
| The changed functions are known for Axum, CakePHP and Laravel only | For Rails, Next.js and Go the number is `Up to`, and often too high: 50 addresses for a change of one endpoint in miniflux |
| `.route_with_tsr(…)` of axum-extra is not read, and no sentence says it | docs.rs: the map has 32 of the 68 route calls of its main file. For `5c2d269` it does not name `/about/builds`, the page that this change is about. **This must be repaired first** |
| `routes!(…)` of utoipa-axum is not read; a sentence says it | crates.io has 49 such lines. The comment can only say that it does not know |
| A changed table or migration is no fact of the change | The comment does not say `This change alters the table domains` |
| A job that uses a changed part is only "may be affected" | The comment does not name it |
| Only the local server gives the differences of 36b | They must also come from a command |
| Most repositories have no description | The names of the files must be enough. The last line says the number |

# The tests

- The text of each example and of each row of D1044, with the exact output.
- The limits: 6, 7, 8 and 5 000 addresses; 60 000 characters.
- Escaping: `@name`, `#12`, a link, HTML, a backtick, `|`, a line end, a sign that turns the
  text. A Markdown reader makes the HTML, and the test finds no link and no
  element that ikarita did not write.
- The action against a local stand-in of the API: no comment, own comment, the mark in
  the comment of another person, a newer head, the answer 403, the same text.
- One time by hand in a test repository: GitHub calls no person and makes no link, and a
  fork gives the job summary.

# The steps of the work

Each step can be released alone.

| Step | What | Size |
| --- | --- | --- |
| 1 | Read `route_with_tsr` and the other route methods of axum-extra. Say it in a sentence when an app uses a form that is not read | small |
| 2 | `ikarita comment --since` prints the text: the facts, the order, the limits, the escaping, `--json`, `--short` | medium |
| 3 | The action, `ikarita comment --on`, the job summary for forks, the stand-in of the API | medium |
| 4 | Try it on ikarita itself and on one public Rails, Go and Rust repository. Then promote it | small |
| 5 | The changed functions for Go, then Rails, then Next.js: `Up to` goes away | large, one release for each |
| 6 | `routes!(…)` of utoipa-axum | medium |
| 7 | The link to the map, when the two problems have an answer | medium |

Steps 1 to 4 are enough to promote ikarita. Step 5 gives the most to the reader after that.

# Related

- [36a — where and why](/spec/36a-where-and-why.md)
- [36b — what an address does now](/spec/36b-address-before-after.md)
- [14c — the commands of sharing](/spec/14c-share-commands.md)
