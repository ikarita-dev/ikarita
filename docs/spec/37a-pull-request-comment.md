---
type: Spec
title: "ikarita spec 37a — a comment in the pull request"
description: "One comment in a pull request says what changed and which URLs use it, for a person who never installed ikarita. The content and its order, the limits, why there is no picture, how to turn it on, the link to the shared map, which is off at the start, a pull request from a fork, the escaping of the text, other hosts, what the tool cannot give today, the tests and the steps of the work."
tags: [ikarita, spec, change, pull-request, ci]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T21:11:00+09:00" }
---

An engineer who never installed ikarita opens a pull request that an agent
wrote. In 30 seconds this person must know **what changed and what uses it**
(questions 3 and 4 of the [brief](/brief.md)). The view Change
([36a](/spec/36a-where-and-why.md), [36b](/spec/36b-address-before-after.md))
gives this answer only to a person who runs ikarita.

The owner said yes to the feature on 2026-12-26. The lead decided the form below
on 2026-12-27; the owner has not confirmed the decisions D1040 to D1057. The command and the
CI job of GitHub are built ([37b](/spec/37b-comment-command.md)). The first real comment is in the public example app, since
2026-12-28. No link was made on GitHub yet.

The comment says **URL**, and not "address" as the page does: the reader has never seen
ikarita (D1053).

# What the person reads

**(D1040)** The comment has only facts of the map, in this order. ikarita uses no
LLM for it: each word comes from the code or from the descriptions that a person or an agent wrote.

1. **The first sentence**: `3 parts changed. 2 of 181 URLs use them.`
2. **The changed parts**, with the first sentence of their description below the
   name, and how many URLs use each one. The most used part is first.
3. **New and lost URLs**: `New URL: /v1/entries/{entryID}/share
   (DELETE, POST)` and `ikarita no longer finds …`. It never says
   "gone" (D962).
4. **What a URL does now** (36b), for example `POST /loans: it can now write
   notices.` At most 4 lines are open.
5. **The URLs to check.** At most 6 are open.
6. **One small line**: the commit that ikarita read, `with no LLM`, and `A list can miss a
   URL.` The name ikarita is a link to its site. How many changed parts have no description is
   there only when the repository has a map in `docs/ikarita/` and a description in it: for
   each other reader it is noise (D1053).

**(D1041) The first sentence is a fact and no alarm.** It never says "can break".

- Where the map compares functions (36b): `1 part changed. 6 of 106 URLs run the changed
  code.`
- In the other frameworks the map knows only that a URL uses a changed file:
  `4 parts changed. 50 of 158 URLs use them.`

**(D1042) The order of the URLs to check:**

1. the ones that run a changed function, or that use another table, service or page;
2. then the ones that use the most changed files;
3. then by name.

With more than 7 URLs, the title is `Check these URLs first.` and the next
sentence gives the reason: `They run the changed code.` or `They use the
most changed files.` The other URLs are in a closed `<details>`. The
approximate ones (D956) have a closed row of their own:
`Perhaps 12 more: the code does not say it for sure`.

**(D1043) What does not count:**

- A file that only lists the URLs (`config/routes.rb`, a file with only
  `mux.Handle` lines) does not make each URL "changed". Its effect is in "new"
  and "no longer finds". In a real change of lobsters this file alone
  gave 177 of 178 URLs.
- A part with no changed file. The map can mark one because a fact about it
  changed, for example its number of URLs.
- Tests and documents. A pull request with only these gets no comment.

**(D1044) The comment says when it does not know.**

| What the map knows | The first sentence |
| --- | --- |
| It does not read the URLs of this framework | `2 parts changed. ikarita does not know which URLs use them.` and `ikarita does not read the URLs of this framework yet.` |
| The app uses a router library that the map does not read | the same first sentence, and `ikarita does not read the routes of utoipa-axum yet: many URLs can be missing.` |
| The app has a route call that the map does not know (D1052) | the same, and `ikarita does not know a route call of this app: URLs can be missing.` |
| It follows the URLs, and none uses the change | `2 parts changed. No URL uses them.` |
| The code does not say it for sure | `2 parts changed. Perhaps 3 of 44 URLs use them.` |
| The changed files only list URLs (D1043) | `1 part changed. It only lists URLs.` |
| It found no URL in the app: a library, a program, or a framework that it does not know | `1 part changed. ikarita found no URL in this app.` and `If this app has URLs, ikarita does not know their framework yet.` |
| It could not read a file | `ikarita could not read a/Cargo.toml:3 after this change. So it does not know all URLs.` |

With such a library and some URLs found, the second sentence stays, and
the first one says `At least 2 of 40 URLs use them.`

**(D1045) The limits.** At most 25 lines are open: 6 parts, 4 differences, 6
URLs. When only one row is over the limit, it shows. A closed list has at
most 200 names, then `+N more`. The whole text has at most 60 000 characters;
GitHub refuses more than 65 536. A small change has a small comment: 9
lines in the first example.

## The examples

These are real changes of public repositories. `ikarita comment` made the text.

| Example | Change | First sentence | Open lines |
| --- | --- | --- | --- |
| Small, Rails | lobsters `5da42d7` | 3 parts changed. 2 of 181 URLs use them. | 9 |
| Usual, Go | miniflux `24a9a31` | 4 parts changed. 50 of 158 URLs use them. | 16 |
| Large, Rails | lobsters `4db13e6` | 18 parts changed. 154 of 178 URLs use them. | 19 |
| Functions, Rust | docs.rs `120306b` | 1 part changed. 6 of 80 URLs run the changed code. | 12 |
| Not known, Rust | crates.io `3965bae` | 1 part changed. ikarita does not know which URLs use it. | 5 |

The small one, complete:

```markdown
**3 parts changed. 2 of 181 URLs use them.**

| Changed part | URLs that use it |
| --- | ---: |
| `app/models/search.rb` | 2 |
| `app/models/search_parser.rb` | 2 |
| `app/views/search/index.html.erb` | 2 |

**Check these URLs.**

- `/search`
- `/search/:q`

<sub>[ikarita](https://ikarita.dev) read the code of 5da42d7, with no LLM. A list can miss a URL.</sub>
```

# No picture

**(D1046)** The comment has no picture and no Mermaid graph. The first three examples
were drawn with both forms:

- With 3 parts and 2 URLs, the graph has 6 lines that all say the same
  thing. It repeats the two lists below it.
- With 6 parts and 6 URLs, about 30 lines cross. No person can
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

- **(D1048)** `ikarita comment` only prints. It uses the network only with `--link` (D1122).
- **(D1056)** One job reads the code and can only read. Another job writes the comment and
  has no code. No key and no secret is necessary.
- **(D1049)** One comment, updated at each push. The job finds it by its hidden first
  line and by its author. When a push takes the change away, the comment says
  `No part of the app changed.`
- An error of ikarita never makes the check red. The reason is in the job summary.

[37b](/spec/37b-comment-command.md) has the job, each case, and what a hostile pull request can
still do.

## The link to the map

**(D1050, D1121)** The comment can have a link that opens the change on the map. A reader who never
installed ikarita then sees the picture, also on a phone. The owner accepted this text on 2026-12-29,
and the docs for users say it with these words:

> GitHub sends a locked map to ikarita.dev at each push. ikarita.dev cannot read it, because the
> key is only in the link. Each person who can read the pull request can open the map. In a public
> repository, this is everybody. In a private one, it is only your team. So the link is off at the
> start. The owner of a repository turns it on one time. When the link is off, the comment shows
> the command `ikarita open --since main`.

```text
ikarita comment --on --link
```

It prints this fact, then writes the job with the link. `ikarita comment --on` alone writes the job
with no link. Each of the two changes the file of the other one, when no person changed it.

| The link | What the comment has |
| --- | --- |
| On | Below the first sentence: `[See this change on the map](…). The link works until 5 January 2027.` It opens the view Change, compared with the base of the pull request |
| Off, or no link could be made | Above the small last line: ``To see this change on the map, run `ikarita open --since main` in this branch.`` |

- **(D1122) `ikarita comment --link` makes the shared map.** Without `--link`, `comment` uses no
  network, as before (D1048). A change of no part makes no comment and no shared map.
- **(D1123) A map of a comment stops after 7 days**, and the comment says the last day (UTC). A map of
  an older push stays until its own last day. To stop it before, a later run needs the key that
  deletes it. A run can keep something only in
  places that a person who can read the repository can read too, so there is no safe place for this
  key. A secret of the repository would be one more thing to set up, and a job cannot write one.
- **(D1124) The comment never fails because of the link.** When the service does not answer, refuses,
  or needs more than 60 seconds, the comment has the command, and the summary of the job has the
  reason.
- **(D1133) The comment counts changed parts, and the map counts boxes.** Each one
  says what it counts: `2 parts changed.` and `~3 changed … Boxes in this picture, compared with …`. A folder that
  only holds a changed file is a marked box and no changed part, one box can
  stand for more changed parts, and the comment leaves out tests and manifests.
- **(D1134)** The map says `… compared with main (d92992e).`: the name that a person
  gave to `--since`, else the base branch, else only the short commit.
- The name of the base branch comes from GitHub. A name with a sign that a shell could read is not
  in the command: then the command has the commit of the base.

# A pull request from a fork

**(D1051)** The token of a fork can only read, so the job that writes does not run. The
text is in the job summary (`$GITHUB_STEP_SUMMARY`). A person finds it with a click on the
check. When the settings of an organization forbid the write, the text is there too.

ikarita never uses `pull_request_target`: this event gives a token that can write
to a job that reads the code of a stranger.

# The text of the repository

A name, a description or a URL can have any sign. An attacker can choose it.

- **A name, a path, a URL** is code. The fence has one more backtick than the
  longest run in the text. A `|` in a table has a `\`.
- **A description**: a word with `@`, `#`, `://` or `www.` at any place in it becomes code, so it
  calls no person and makes no link (D1081). GitHub makes a link after a sign too, as in
  `x(www.a.example)`. An e-mail address, `mailto:` and `xmpp:` need an `@`. A number of a commit or
  of an issue (`GH-12`) after a sign is code too. An HTML entity for `@` is not enough: GitHub can look for
  names after it makes the HTML. `&`, `<` and `>` become entities. The other signs of
  Markdown get a `\`.
- Line ends become one space. Control signs and signs that turn the direction of the text go
  away.
- A description that is only a link does not show. A sentence stops
  after 140 characters.
- The commit message, the title and the branch are not in the comment.

# Other hosts

`ikarita comment --since <revision>` prints the Markdown on the standard output, and
`--json` gives the same facts. Each CI can post it.

| | Covered | Not covered |
| --- | --- | --- |
| GitHub.com | the file, the comment, the job summary | |
| GitHub Enterprise Server | the text | the job is not tested there |
| GitLab, Forgejo, Gitea | the text, with tables and `<details>` | no file, no update in place; nothing is tested yet |
| Bitbucket, Azure DevOps | the text | `<details>` can show as text; nothing is tested |

For a host that does not show `<details>`, `--short` leaves out the closed
lists and says their numbers.

# What the tool cannot give today

| Gap | Effect on the comment |
| --- | --- |
| The changed functions are known for Axum, CakePHP and Laravel only | For Rails, Next.js and Go the number is the URLs that use a changed file, and it is often high: 50 URLs for a change of one endpoint in miniflux |
| `routes!(…)` of utoipa-axum is not read; a sentence says it | crates.io has 49 such lines. The comment can only say that it does not know |
| A changed table or migration is no fact of the change | The comment does not say `This change alters the table domains` |
| A job that uses a changed part is only "may be affected" | The comment does not name it |
| Most repositories have no description | The names of the files must be enough |

# The tests

- The text of each example and of each row of D1044, with the exact output.
- The limits: 6, 7, 8 and 5 000 URLs; 60 000 characters.
- Escaping: `@name`, `#12`, a link, HTML, a backtick, `|`, a line end, a sign that turns the
  text. A Markdown reader makes the HTML, and the test finds no link and no
  element that ikarita did not write.
- The job against a local stand-in of the API (37b).
- One time by hand in a test repository: GitHub calls no person and makes no link, and a
  fork gives the job summary.

# The steps of the work

Each step can be released alone.

| Step | What | Size |
| --- | --- | --- |
| 1, built | Read `route_with_tsr` and the other route methods of axum-extra. Say it in a sentence when an app uses a form that is not read | small |
| 2, built | `ikarita comment` prints the text: the facts, the order, the limits, the escaping, `--json`, `--short` | medium |
| 3, built | The job, `ikarita comment --on`, the job summary for forks, the stand-in of the API | medium |
| 4, waits for the owner | The first real comment. Try it on ikarita itself and on one public Rails, Go and Rust repository. Then promote it | small |
| 5, after feedback | The changed functions for Go, then Rails, then Next.js: the first sentence says `run the changed code` | large, one release for each |
| 6, after feedback | `routes!(…)` of utoipa-axum | medium |
| 7, built | The link to the map (D1121 to D1124) | medium |

Steps 1 to 4 are enough to promote ikarita. Step 5 gives the most to the reader after that.

# Related

- [36a — where and why](/spec/36a-where-and-why.md)
- [36b — what an address does now](/spec/36b-address-before-after.md)
- [14c — the commands of sharing](/spec/14c-share-commands.md)
