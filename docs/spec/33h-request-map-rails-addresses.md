---
type: Spec
title: "ikarita spec 33h — the addresses to check in a Ruby on Rails app"
description: "How the Ruby reader follows each route of a Rails app to the code, the views and the files for the browser that it can use, which steps are approximate, what gives no address, what the list can miss, and the comparison with five public apps."
tags: [ikarita, spec, reader, ruby, rails, impact]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T00:20:00+09:00" }
---

A person changes a model, a partial or a service of a Rails app and asks: which
addresses can break? The views Impact and Change and the committed map answer
with `Addresses to check`, as for the other frameworks
([33a](/spec/33a-request-map.md), [33c](/spec/33c-request-map-rust.md)). This
file has only what is different for Rails (D950). The picture is in
[33f](/spec/33f-request-map-rails.md).

- The card says `Each of these routes can use this file.` (D835): the map reads
  the code and does not run it.
- A route in the closed row `approximate` can use the file, but the code does not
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
| `render`, or an action with no `render` | the view, its partials, and the layout that the call, the class or the name gives (`layout: "auth"`, `layout false, only: :index`); `render @repairs` shows `repairs/_repair`. An action that the class above has looks in the folder of its own class first |
| `has_rich_text :body`, and a view that shows `note.body` | the layout of Action Text |
| a view | the helpers and the methods of `helper_method`; the files for the browser; the controllers of Stimulus |

The code that the app declares in `config.autoload_paths` is code of the app
too. A route whose action is in no class and that has no view has no addresses:
Rails answers that there is no such page.

An action has no view with its name when **each** way through it ends in a
`redirect_to`, a `redirect_back`, a `head`, a file (`send_data`, `send_file`) or a `render`
of data or of another view, for example `render json: @room` (D1031). One way without it keeps
the view. `render locals: { … }`, `render layout: false` and `render status: :created` show the
view with its name. `format.json { render "x" }` says nothing about the other formats, so the
page or the stream with the name of the action stays.
`render layout: false` gives no layout.

A constant leads to the file that has code for it. `Rails.configuration` does not lead
to a file of the app with `module Rails` around its own module.

## The callbacks that run for an action

The reader goes through the calls of the classes in the order of Ruby: the class above
first, then the modules in the order of `include`, then the class (D1030). A module that
the class above has already does not run again.

| The code | What the reader does |
| --- | --- |
| `skip_before_action :check` | the check does not run for any action of the class and of the classes below |
| `only:` and `except:`, also a list with a name in the same file (`except: PUBLIC`) | the callback or the skip is only for these actions |
| `allow_guests`, a method of the class that calls `skip_before_action` | the skip counts, with and without options. `**options` and `only: only` pass the options on, and the method can call another one |
| `with_options only: :index do … end` | each call in the block has the options |
| a second `before_action` with the same name | the last one wins, as in Rails |
| `prepend_before_action` | as `before_action`, before the others |
| `base.before_action` in `self.included(base)` | as in `included do` |
| a skip with `if:` or `unless:`, or a list that the reader cannot read | the check runs perhaps: approximate |

A skip that the reader misses is a serious fault: the map then says that a sign-in check
protects an address that is open.

A file can have more than one class. The class of the file is the one with the name of the
file. `class LoginError < StandardError` before the controller does not take its layout away.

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
   calls it, perhaps on another class. The same is true when only the class below
   has the method: `ApplicationController` calls `current_user` of a sign-in gem, and
   one class below it has its own.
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
- a rich text that a view shows in another form than `message.body` or
  `message.body.to_s`: the layout of Action Text then has no address.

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
Roda have no path of a request and no addresses to check. An address of a mounted
engine is the one that the engine writes, with no prefix of `mount`
([27e](/spec/27e-ruby-rails-later.md)). The way of one address
([35a](/spec/35a-follow-one-address.md)) is not there for Rails.

# The comparison with public apps

Five public apps, read only, on 2026-12-26. A pair is one file with one address.
The numbers are the ones of the code with all rules below.

| App | Routes | Pairs | Approximate pairs | Ruby files of the app with an address | Views with an address |
| --- | --- | --- | --- | --- | --- |
| lobsters | 204 | 6 915 | 788 | 123 of 137 | 130 of 134 |
| once-campfire | 180 | 6 897 | 574 | 158 of 187 | 121 of 134 |
| rails-realworld-example-app | 19 | 129 | 12 | 12 of 15 | 10 of 13 |
| mission_control-jobs (an engine) | 25 | 808 | 0 | 27 of 31 | 49 of 54 |
| mastodon | 754 | 92 196 | 32 312 | 1 225 of 1 301 | 313 of 388 |

`Pairs` has only the ones that are not approximate. The number of files is
the one of `app/`. In `lib/` of the engine, 14 files have no address, because only
the start of the engine loads them (D952). Some of them run for a request, through
an object of a gem that the code does not name.

**A random sample** of this code, read by hand: 80 pairs, 16 of each app, and 40
approximate pairs (16 of mastodon, 10 of lobsters, 10 of once-campfire, 4 of
rails-realworld-example-app; the engine has none).

| | The address can use the file | It never does |
| --- | --- | --- |
| 80 pairs | 79 | 1 |
| 40 approximate pairs | 25 | 15 |

A sample before these last rules had 76 and 4, and 30 and 10. A sample of 40 has a
wide error, so the approximate pairs are not proved to be worse than before. Each
sample has new pairs. The sample before this one found the fault of `module Rails` and
the one of `validates :short_id`.

## Why an address is wrong

**The 1 of the 80:** a value decides. A `case` of the code can make a serializer of a
reaction, and this address asks only for a status. No rule is possible: the map does
not run the code.

**The 15 of the 40:**

| Cause | Number | A rule that is possible |
| --- | --- | --- |
| A module or a class above calls a method that several controllers have, and the list has the one of another controller | 4 | the method of the controller of the route (not there yet, below) |
| A type or a value decides: `case notifiable`, a list of activities, a callback with `if:`, a new record or not | 11 | none |

## What each rule did

| Cause | The rule |
| --- | --- |
| A `save` with no check | the event has no check (D955) |
| The format: a page shows no JSON partial when it has the HTML one; `render` in `format.json` shows no HTML view; `formats: :html` | the lookup of Rails |
| A partial takes the method of another controller with the same name | the controller of the route wins |
| `@story.save` when one action makes the story and another one finds it; `becomes!` | the value that this action and its callbacks give; the last callback wins |
| A class is only named, and a method that it replaces counts | the method counts only when the class above, or a file that names the class, calls it. A call on a class of a gem is not such a call: 2 744 approximate pairs less in mastodon |
| A method that only a class below has | approximate: 5 846 pairs in mastodon were exact and wrong or not proved |

| The action always answers with `redirect_to` or `head`, but the list had the view with its name | the action has no view |
| `render layout: false` had the layout; `layout false, only: :index` took it from each action | the layout of the call, then the one of the class for this action |
| `Rails.configuration` led to the only file with `module Rails` around its own module | the module is of a gem: 1 517 pairs less in mastodon, 741 of them for this one file |
| `validates :short_id` led to the class `ShortId` | it names a value; only `validates_with ShortIdValidator` names a class |

These rules add addresses:

- `super` runs the method above.
- `push_bulk` and `perform_bulk` start a job.
- Ruby looks for the class above from outside the new class, so
  `class Api::RoomsController < RoomsController` has the actions of
  `RoomsController`. In mastodon two routes got 264 pairs, and no pair is gone.
- An action of the class above shows the view of the class of the route.
- `render "x", layout: "auth"` shows this layout: 2 698 pairs in mastodon, because each
  controller can show one page with it.

The 72 pairs that are gone in once-campfire were all read. 60 are HTML partials with
their helpers and scripts, on a JSON page. 8 are the page `show.html` of an `update`
that never shows it. 4 are JSON partials of a `create` with `formats: :html`. Two of
the 72 can be right: the class of an emoji, when a message has one.

The 232 pairs that are gone there after the rules for redirects and layouts were all read:
188 are the view of `Rooms::OpensController#show` and `Rooms::ClosedsController#show`,
which only redirect, and 44 are the layout of two lists with `layout: false`. No right pair
is gone. The other rules took 21 pairs from lobsters. Two of them, `message.rb` for
the two routes of a mail to the moderators, were right by accident: a check of the type
names the class, but the list had it because of `validates :message`.

## The time

The release build on mastodon (`ikarita open`, three runs each in turn on one
computer, on 2026-12-26): 0.1.0-alpha.32 takes 1.09, 1.09 and 1.17 s, this code 1.41, 1.48
and 1.74 s. The middle values are 1.09 s and 1.48 s: 36 % more. The most memory goes from
127 to 165 MB. The final code, five runs each in turn on a quiet computer:
0.1.0-alpha.35 takes 1.01 to 1.67 s and 0.1.0-alpha.36 1.43 to 1.52 s. The middle values
are 1.09 s and 1.46 s. In the speed test, Ruby had 1.25 of its old usual share (at most 1.5) on a quiet
computer and up to 1.52 on a busy one, so its usual share has a new number (D957). It
grows 3.45 times for 4 times the files.

# Not there yet

- **The method of the controller of the route.** A module or a class above calls
  `current_account`, and several controllers have their own method with this name. The list
  has the ones of all of them, as `approximate`. The code of the route says which one runs,
  so a rule can keep only this one. It concerns at most 7 117 pairs in mastodon, and 4 of
  the 15 wrong ones of the sample.
- The way of one address ([35a](/spec/35a-follow-one-address.md)) for Rails.

# The approximate addresses are in one closed row

The rules are the same for each language, and they are in
[33a](/spec/33a-request-map.md) and [09c](/spec/09c-committed-map-pages.md) (D956). The reason came from Rails:
in the first sample of 40 approximate pairs, 14 never use the file. Between the exact
ones they made a person trust each row less.

```text
Addresses to check                         5 of 27 routes
  ... the exact addresses ...
  +1 approximate: the code does not say it for sure
```

Before, one list had both, and each number counted both. Only when more than half of
the routes of the app were approximate, the list had the exact ones only (D790). In the
committed map, more than 16 of the two together gave `More than 16 routes`, so
approximate ones could hide exact ones (D791).

**The same form is good for all languages.** The data has the two lists for each file
already, so its form did not change.

| Language | What is approximate | With the closed row |
| --- | --- | --- |
| CakePHP, Laravel | a method that only a template calls | the same meaning |
| Rust | a trait with more than one implementation, a template that `match` chooses | the same meaning; these are often right, and a person sees them with one click |
| Go | an interface with several types, a function from a map or a list | 25 of 5 581 pairs in three apps: the row is rare |
| Next.js | an address with a hole, `error` and `not-found` | the same meaning; its one row for a folder stays for the exact ones |
| Rails | a name that suggests a class, a method that a class replaces | about a quarter of the pairs in mastodon leave the list |

# The check of the callbacks

On 2026-12-26 the callbacks of the actions of seven public apps were compared before and after
D1030: once-campfire, fizzy, gumroad, discourse, forem, mastodon and lobsters.

| App | What was wrong before |
| --- | --- |
| once-campfire | the sign-in check for 15 actions that are open |
| fizzy | the sign-in check for 31 open actions; 23 actions without the check that refuses the access of an outside app (OAuth) |
| gumroad | the sign-in check for 33 actions and the check of the rights for 27, each with a list of actions that has a name, for example `PUBLIC_ACTIONS` |
| discourse | two checks of the sign-in for 4 actions that skip them |
| mastodon | one check for one action |
| forem, lobsters | no callback was wrong; in lobsters 7 addresses had no layout |

In mastodon 1 566 pairs of a file and an address are new, and all are approximate. A sample
was followed step by step: a request can delete an account that is gone, and the reader now
reads the records that go with it, in `with_options dependent: :destroy`.

Then 20 controllers of six of these apps, drawn with a fixed seed, were read by hand, with one
action each: 12 where the answer changed and 8 others, so it is no sample of all controllers.
The code before was wrong for 11 of them. The new code is right for 19. For one, discourse
makes the list of the actions when it runs, and two callbacks are approximate that do not run.

# The check of the views for data

On 2026-12-27 the same seven apps and rails-realworld-example-app were compared before and after
D1031.

- **forem:** 6 addresses of `/api/listings` lose a view. The action answers `render json: []` or
  `render json: {}`.
- **discourse:** 2 addresses of `/session/otp/:token` get the page that they show, with its layout.
- **fizzy:** 10 addresses, for example `PATCH /cards/:id`, get the stream with their name. A
  view for JSON hid it.
- The other apps have no difference.

Ten actions with a `render` and a view of their name were drawn with a fixed seed, and their
answer was written from the code before the comparison. All ten show this view. The first form
of the rule was right for nine. The tenth is in fizzy, and it led to the rule about
the other formats.

# The tests

- `crates/reader-ruby/src/tests/addresses.rs`: the callbacks with their options,
  the views, the events of a record, a name alone, the helper of a controller,
  and an engine that loads a file when it starts.
- `crates/reader-ruby/src/tests/addresses/`: `not_reached.rs` has each rule that takes
  addresses away, `places.rs` an engine, `super` and the classes above and below,
  `views.rs` the views that Rails finds by a rule, the redirects and the layouts,
  `skips.rs` the callbacks that a class skips.
- `crates/reader-ruby/src/routes/options_tests.rs`: `with_options` (27e).
- The examples `ruby-rails-workshop` and the other Rails examples have the lists
  in their expected maps.

# The decisions

D950 to D959, D1030 and D1031, in [the decisions](/decisions.md).
