---
type: Spec
title: "ikarita spec 33h — the addresses to check in a Ruby on Rails app"
description: "How the Ruby reader follows each route of a Rails app to the code, the views and the files for the browser that it can use, which steps are approximate, what gives no address, what the list can miss, and the comparison with five public apps."
tags: [ikarita, spec, reader, ruby, rails, impact]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-26T05:04:00+09:00" }
---

A person changes a model, a partial or a service of a Rails app and asks: which
addresses can break? The views Impact and Change and the committed map answer
with `Addresses to check`, as for the other frameworks
([33a](/spec/33a-request-map.md), [33c](/spec/33c-request-map-rust.md)). This
file has only what is different for Rails (D950). The picture is in
[33f](/spec/33f-request-map-rails.md).

- The card says `Each of these routes can use this file.` (D835): the map reads
  the code and does not run it.
- A route with the word `approximate` can use the file, but the code does not
  prove it.
- The stops, the starts and the steps are the facts of
  [33d](/spec/33d-request-map-rust-work.md). The core makes the lists.

# What the reader follows

It starts at the action of each route (27e). Each file on the way has the
address.

| From | To |
| --- | --- |
| an action | its method, or the one of a class above; the callbacks that run for it, with `only:`, `except:` and `skip_before_action`; the methods of `rescue_from` |
| a class | its modules, its class above, and each class that its body names |
| a constant (`Repair.finished`) | the file of the class, and the method or the scope |
| a name (`repair`, `@repair`) | the class that the code gives to it |
| an association, `includes(...)`, `delegate` | the model of the association |
| a call that saves, checks or deletes a record | the callbacks and the validators of this event (below) |
| `perform_later`, `perform_async`, a method of a mailer | the job, the mailer and its view |
| `authorize @repair` | `RepairPolicy` and its method |
| `Current.user` | the class of `Current`, and what the code puts in it |
| `render`, or an action with no `render` | the view, its layout, its partials; `render @repairs` shows `repairs/_repair` |
| a view | the helpers and the methods of `helper_method`; the files for the browser; the controllers of Stimulus |

The code that the app declares in `config.autoload_paths` is code of the app
too. A route whose action is in no class and that has no view has no addresses:
Rails answers that there is no such page.

## What happens to a record

A callback runs only for its own event (D955). An address has the callback only
when its code causes the event.

| The code | The events |
| --- | --- |
| `create`, `find_or_create_by`, `save` on a record from `new` | checked, created, saved |
| `update`, `save` on a record from the database | checked, updated, saved |
| `save` on a record that can be one of the two | checked, saved; created and updated are approximate |
| `save(validate: false)`, `update_attribute` | the same with no check |
| `destroy`, `destroy_all` | deleted; also the records of `dependent: :destroy` |
| `touch` | touched |
| `update_all`, `delete_all`, `insert_all`, `upsert` | none |

- The code around a `save` counts: in `unless new_record?` and in
  `if persisted?` the record is not a new one.
- A validator has the addresses that check a record, not each address that uses
  the model: `validates_with X`, and `validates :name, username: true` for
  `UsernameValidator`.
- A callback with `if:` is not approximate. The code names it, and the condition
  is a part of what the person must check.

# What is approximate

1. Only the name suggests the class: `current_user` and a parameter `repair`
   suggest `User` and `Repair`. It counts only when the app has a model with this
   name.
2. More than one class can have the method: a helper with the same name in two
   files, or a module that calls a method of the classes that include it. When
   each controller that shows a view defines the method, only these controllers
   count.
3. A class has a method that its class above or a module has too. The code above
   calls it, perhaps on another class.
4. `save` on a record that can be new or not.
5. Each step after an approximate one.

A name alone that suggests no model gives no address.

# What gives no address

**The code that starts the app** (D952). The body and the blocks of a class below
`Rails::Engine`, `Rails::Railtie` or `Rails::Application` run one time, when the
app or the engine starts. Each address needs them, so a list of all addresses
would not help the person. A file that only this code loads has the line
`The map found no route that uses it.` When the code of a route also reaches the
file, the route stays. A method of such a class counts as each other method.

The settings (`config/`), the migrations and the tests have no list.

# What the list can miss

The card says it in one sentence: `An address that uses it only through a gem, or
through an object that the code does not name, is not in this list.` For example:

- a class that a gem calls: a strategy of a sign-in gem, an adapter of a queue, a
  serializer that a gem finds by its name;
- a module that the start of the app puts in a class of Rails or of a gem;
- a routes method of a gem: `devise_for` and `use_doorkeeper` give no routes on
  the map;
- a method that `send` calls with a name from a variable;
- a class that a file of settings names;
- a view that Rails itself shows: the text of Action Text has the layout
  `layouts/action_text/contents/_content`;
- the view of a controller for an action that it takes from the class above, when
  that action has `render :show`.

The list can also have an address that never uses the file, because a value
decides:

- a condition that this address never meets. The code can reach the file, so the
  route is not approximate;
- a method that another class replaces and that this address never calls. It is
  approximate, and a rule removes only a part of them (below);
- a module or a constant in the body of a class that the route uses, when no
  method of it runs.

# What the map covers

This covers Rails, and Rails engines. The routes of Sinatra, Hanami, Grape and
Roda have no path of a request and no addresses to check. The way of one address
([35a](/spec/35a-follow-one-address.md)) is not there for Rails.

# The comparison with public apps

Five public apps, read only, on 2026-12-26. A pair is one file with one address.
The numbers are the ones of the code with `super` and the rules below.

| App | Routes | Pairs | Approximate pairs | Ruby files of the app with an address | Views with an address |
| --- | --- | --- | --- | --- | --- |
| lobsters | 204 | 6 932 | 792 | 123 of 137 | 130 of 134 |
| once-campfire | 180 | 6 951 | 582 | 158 of 187 | 120 of 134 |
| rails-realworld-example-app | 19 | 129 | 12 | 12 of 15 | 10 of 13 |
| mission_control-jobs (an engine) | 25 | 808 | 0 | 27 of 31 | 49 of 54 |
| mastodon | 754 | 95 500 | 29 890 | 1 224 of 1 301 | 311 of 388 |

`Pairs` has only the ones that are not approximate. The number of files is
the one of `app/`. In `lib/` of the engine, 14 files have no address, because only
the start of the engine loads them (D952). Some of them run for a request, through
an object of a gem that the code does not name.

**A random sample**, read by hand in the code: 80 pairs, 16 of each app, and 40
approximate pairs. It is older than `super` and the rules below, so a new sample
is necessary.

| | The address can use the file | It never does |
| --- | --- | --- |
| 80 pairs | 76 | 4: a value or a condition decides |
| 40 approximate pairs | 26 | 14 |

About 13 of the 76 are right only because a class that the route uses names the
module or the constant. The rule for a save with no check removes 3 of the 14. The first count
was 27 and 13: a second reading found one more, a JSON view that Rails never shows
at this address.

## Why an address is wrong

"Of the 14" is the number in the sample. Each rule is built, but the last column
says where it does not do all of its work.

| Cause | Of the 14 | The rule | What it does not do |
| --- | --- | --- | --- |
| A `save` with no check | 3 | the event has no check (D955) | – |
| A condition, a type or a fixed value decides: `if:` of a callback, `case notifiable`, `return` before the call, `show_terms: false` | 6 | none: the map does not run the code | all of it |
| The format: a page shows no JSON partial when it has the HTML one, and `render` in `format.json` shows no HTML view | 2 | the lookup of Rails | `formats: :html` in a controller still gives the JSON partial too |
| A partial takes the method of another controller with the same name | 1 | the controller of the route wins | – |
| `@story.save` when one action makes the story and this one finds it | 1 | the value that this action and its callbacks give | it does not know the class that `becomes!` names |
| A class is only named, and a method that it replaces counts | 1 | the method counts only when the class above, or a file that names the class, calls it | it removes almost nothing in mastodon (below) |

**What `super` and the rules changed**, for all five apps:

| App | New pairs | Pairs that are gone | Approximate before, not now | Approximate pairs: new, gone |
| --- | --- | --- | --- | --- |
| lobsters | 0 | 0 | 17 | 0, 23 |
| once-campfire | 92 | 70 | 0 | 50, 164 |
| rails-realworld-example-app | 0 | 0 | 0 | 0, 0 |
| mission_control-jobs | 0 | 0 | 0 | 0, 4 |
| mastodon | 1 244 | 0 | 2 135 | 672, 0 |

In once-campfire, 14 more pairs are approximate now and were not before.

- **The 70 that are gone**, all read: 66 never use the file. Two use it: a JSON page
  shows the text of a message, and Action Text puts its layout around it. The old
  list had this layout only through an HTML partial that the page never shows. Two
  more can use the class of an emoji, when a message has one.
- **Of the 164 approximate ones that are gone, 12 were right.** Four need
  `@room.becomes!(Rooms::Open)`: the callbacks of the new class run. Eight are the
  JSON partials of a controller that takes `update` from the class above and has its
  own `show.json`.
- **The new pairs of mastodon** come from `push_bulk` and `perform_bulk`, which start a
  job for each item (1 099), from a partial of a text e-mail (2), and from `super` with
  or without a rule (143). Of 15 random ones of the first two groups, 14 can use the file and 1 never does: a fixed
  value decides.
- **Ten random new pairs of `super`:** 9 can use the file. One never does: the
  controller asks for `formats: :html`, and the list has the JSON partial.
- **A class that is only named** still counts in mastodon. A file that calls a class of
  a gem (`Preloader.new(…).call`) looks as if it calls an object with no known class,
  so `AccountSearchService#call` stays. In a simulation, the repair removes 2 744
  approximate pairs and no other one.
- **The 4 of the 80** all have a condition or a value: a moderation with no comment
  (2), and a part of a form or a pin that this address never uses (2). No rule removes them. To
  call each step in a condition approximate would move many right addresses too. The steps do not record a condition, so this loss is not measured.

# Proposed: the approximate addresses in one closed row

Proposed in D956, for each language. It is not built.

**Today** ([33a](/spec/33a-request-map.md)), the card has one list: the exact
addresses first, then the ones with the word `approximate`. The number on the box
and in the heading counts both. Only when more than half of the routes of the app are
approximate, they do not count, and the list does not say which they are
(D790). In the committed map ([09c](/spec/09c-committed-map-pages.md)) a line has
the exact ones, then `approximate:` and the others. With more than 16 of the two together it
says only `More than 16 routes`, so approximate ones can hide exact ones.

**The card:**

```text
Addresses to check                         16 of 27 routes
  ... the exact addresses, as today ...
  +12 approximate: the code does not say it for sure
```

1. The list has the exact addresses only. The first 16 rows show, then `+N more`.
2. The approximate ones are in one closed row at the end. A click opens them. Its
   number counts addresses, as the heading does. An address that is also exact is not in it.
3. The heading and the box count the exact ones only. So do the rows of the files on the card
   of a folder.
4. **With no exact address,** the row is open, so the card is never empty. The
   box says `12 approximate`, because a box with no number looks as if nothing uses
   the part.
5. The special case of D790 goes away: a long approximate list is closed, and a
   person can still open it.

**The committed map:** the limit of 16 counts the two lists apart, so the exact ones always
show when they are at most 16. More than 16 others are `approximate: more than 16 routes`.

**The same form is good for all languages.** The data has the two lists for each file
already, so its form does not change.

| Language | What is approximate today | With the closed row |
| --- | --- | --- |
| CakePHP, Laravel | a method that only a template calls | the same meaning |
| Rust | a trait with more than one implementation, a template that `match` chooses | the same meaning; these are often right, and a person sees them with one click |
| Go | an interface with several types, a function from a map or a list | 25 of 5 581 pairs in three apps: the row is rare |
| Next.js | an address with a hole, `error` and `not-found` | the same meaning; its one row for a folder stays for the exact ones |
| Rails | a name that suggests a class, a method that a class replaces | about a quarter of the pairs in mastodon leave the list |

# The tests

- `crates/reader-ruby/src/tests/addresses.rs`: the callbacks with their options,
  the views, the events of a record, a name alone, the helper of a controller,
  and an engine that loads a file when it starts.
- `crates/reader-ruby/src/tests/addresses/not_reached.rs`: each rule that takes
  approximate addresses away.
- `crates/reader-ruby/src/routes/options_tests.rs`: `with_options` (27e).
- The examples `ruby-rails-workshop` and the other Rails examples have the lists
  in their expected maps.

# The decisions

D950 to D956, in [the decisions](/decisions.md).
