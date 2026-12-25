---
type: Decision Log
title: Initiatives of the lead
description: "What the lead chose to build with no question to the owner, why it helps a person to understand their app, and how to take it back."
tags: [ikarita, initiatives]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-26T04:29:00+09:00" }
---

# Initiatives of the lead

On 2026-12-25 the owner asked the lead to keep improving ikarita and to
document each initiative. The test for each one: **does it help a person to
see how the code fits together and how the data moves through it?** Work that
does not help is not built.

Each row says what the lead chose, which question of the
[brief](/brief.md) it answers, and how to take it back. The rules of a
feature are in its spec and in the [decisions](/decisions.md), with the words
"Proposed by the lead". The owner can change each one.

The lead still asks the owner before it raises a limit that the owner set
(D338) and before it deletes a branch. On 2026-12-25 the owner allowed up to
256 000 bytes for the style and the script (D748), only when a feature needs it.

| # | Date | Initiative | Why it helps | State | How to take it back |
| --- | --- | --- | --- | --- | --- |
| I1 | 2026-12-25 | **The addresses to check after a change** (release C of [33a](/spec/33a-request-map.md)), for CakePHP and Laravel: the card of a changed file names the addresses that show it. | Question 4: a person knows what a change impacts, in words that they can open in a browser. | in `0.1.0-alpha.28` (D786 to D794); the title is `Addresses to check`. For Next.js it is built on the branch `feat/next-addresses` ([33g](/spec/33g-request-map-nextjs.md), D921 to D924) | remove the section of the card, the numbers on the boxes and the section of the committed map; the map data stays |
| I2 | 2026-12-25 | **The page leaves out the comments of its own script and style.** The source keeps them. | It gives room for I1 and I4 and keeps the limit of 192 000 bytes (D748). | in `0.1.0-alpha.28` (D785) | one step of the build of the view |
| I3 | 2026-12-25 | **The speed tests compare two sizes on the same machine.** A slow machine stopped a release two times on 2026-12-24, with no slower code. | It helps no reader directly. It keeps the releases reliable, and it finds a rule that grows too fast. | in `0.1.0-alpha.28` (D800, D801) | revert the branch; the old limits come back |
| I4 | 2026-12-25 | **Follow one address:** a person chooses a URL, and the picture shows only its way: the route, the code, the models and tables that it reads or writes, the page that comes back. | Questions 1 and 2: the first picture shows how all requests move; this shows how the data of one request moves. | for CakePHP and Laravel in `0.1.0-alpha.29` ([35a](/spec/35a-follow-one-address.md), D850 to D856); each address on a card follows its way, with a field that finds it, in `0.1.0-alpha.30` (D890 to D892); for Rust with Axum ([35b](/spec/35b-follow-one-address-rust.md), D900 to D905) in `0.1.0-alpha.32`; Go comes after it | a row selects its file again; remove the key `ways` of the snapshot; the owner accepted the form from its pictures on 2026-12-25 |
| I6 | 2026-12-25 | **The path of a request for Rust, then Go** (a part of release E of [33b](/spec/33b-request-map-work.md), moved up): the routes, the handlers, the code that asks the database with the names of its tables, the templates. When one App at the root answers the requests, its picture is the first picture, also with other Apps in the repository. | Questions 1 and 2. The owner looked at a CakePHP app and at a Rust app on 2026-12-25: the first one shows how a request moves, the second one does not. | for Rust with Axum ([33c](/spec/33c-request-map-rust.md), [33d](/spec/33d-request-map-rust-work.md), D830 to D849, D871 to D873) and Go with net/http, chi, Gin, Echo and gorilla/mux ([33e](/spec/33e-request-map-go.md), D860 to D870, D874, D875) in `0.1.0-alpha.30`, with the addresses to check; the owner confirmed the form of the picture for Rust | each framework is a part of its reader |
| I5 | 2026-12-25 | **The path of a request for more frameworks** (releases D and E of [33b](/spec/33b-request-map-work.md)): Django, Symfony, FastAPI and Flask first; Rails and Next.js are I9. | The same picture for any user on any stack, not only for PHP. | after I6 | each framework is a part of its reader |
| I7 | 2026-12-25 | **Read a file in the map.** A click on a file of the list opens it: a Markdown file as a formatted document, each other text file as plain text with line numbers. The owner asked for the Markdown files; the lead added the other text files, because a click on them also opens nothing. Only `ikarita open` in a terminal shows the text: the local server reads the file at the click. A shared map and a page of `--out` never hold the text of a file. | Question 2: the documents and the code say what a part does, and the person does not leave the map. | in `0.1.0-alpha.28` ([34a](/spec/34a-read-files.md), D810 to D815) | remove the route of the local server and the files of the reader part |
| I8 | 2026-12-25 | **A picture of the impact that a person can read in a full folder.** In a folder with many parts that use each other, the view Impact draws the lines of all of them. The selected part, what uses it and what it uses must stand out, and the rest must be quiet. | Question 4: the card answers it, but the picture of a folder with 27 tables is a net of lines. | in `0.1.0-alpha.29` (12b, 12c, D840 to D843) | the lines of the other parts show again; the owner accepted the form from its pictures on 2026-12-25 |
| I9 | 2026-12-25 | **The path of a request for Rails, then a new example on the home page, then Next.js (the owner asked for it).** The routes, the controllers, the models with the names of their tables, the views, the scripts, the services and the e-mails of a Rails app. | Questions 1 and 2, for one more framework: a person sees with no click how a request moves and where the data goes. | for Rails in `0.1.0-alpha.31` ([33f](/spec/33f-request-map-rails.md), D881 to D889, D894 to D897), with the example `ruby-rails-workshop`; the addresses to check and the way of one address for Rails come later. Next.js is built on the branch `feat/next-request` ([33g](/spec/33g-request-map-nextjs.md), D910 to D923), with the example `js-next-workshop`; the owner accepted its form. The home page with the two bike workshops, Next.js first, with a switch to Rails, is built on the branch `feat/home-page` (D925 to D929) and waits for the owner | each framework is a part of its reader; the shared words of the picture are one module of the core |
| I11 | 2026-12-26 | **The texts say: "ikarita itself uses no LLM. It reads your code and draws the map."** A person who saw ikarita asked if it uses an LLM. The owner chose the words. They are the same in the README, on the home page, on the page Start of the guide, in `llms.txt` and in `setup.md`. | All four questions: a person trusts the map more when they know that it comes from the code. | in `0.1.0-alpha.32` | remove the two sentences in each place |
