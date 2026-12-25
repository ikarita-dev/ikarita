//! The addresses to check in a Rails app (33h), on small apps in memory:
//! the files that each route reaches, by sure steps or by each step.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Facts, Stop};

use super::read;

mod not_reached;

/// The code that starts each app of these tests.
const BASE: &[(&str, &str)] = &[
    ("Gemfile", "gem \"rails\"\ngem \"pg\"\n"),
    (
        "config/application.rb",
        "module Desk\n  class Application < Rails::Application\n  end\nend\n",
    ),
    (
        "app/controllers/application_controller.rb",
        "class ApplicationController < ActionController::Base\nend\n",
    ),
    (
        "app/models/application_record.rb",
        "class ApplicationRecord < ActiveRecord::Base\nend\n",
    ),
];

fn app(files: &[(&str, &str)]) -> Facts {
    let own = |path: &str| files.iter().any(|(own, _)| *own == path);
    let base = BASE.iter().filter(|(path, _)| !own(path));
    let all: Vec<(&str, &str)> = base.chain(files).copied().collect();
    read(&all)
}

/// `exact`, `approximate` or `none`: how a route reaches a file.
fn way(facts: &Facts, label: &str, file: &str) -> &'static str {
    let mut starts = facts.starts.iter();
    let start = starts.find(|start| start.label == label);
    let start = start.unwrap_or_else(|| panic!("no route {label}"));
    let mut next: BTreeMap<&Stop, Vec<(&Stop, bool)>> = BTreeMap::new();
    for step in &facts.steps {
        next.entry(&step.from)
            .or_default()
            .push((&step.to, step.sure));
    }
    let reaches = |only_sure: bool| {
        let mut open: Vec<&Stop> = start.to.iter().collect();
        let mut seen = BTreeSet::new();
        while let Some(stop) = open.pop() {
            if seen.insert(stop) {
                let to = next.get(stop).into_iter().flatten();
                open.extend(
                    to.filter(|(_, sure)| *sure || !only_sure)
                        .map(|(to, _)| *to),
                );
            }
        }
        seen.iter().any(|stop| stop.path == file)
    };
    match (reaches(true), reaches(false)) {
        (true, _) => "exact",
        (false, true) => "approximate",
        _ => "none",
    }
}

fn check(facts: &Facts, cases: &[(&str, &str, &str)]) {
    for (label, file, expected) in cases {
        assert_eq!(way(facts, label, file), *expected, "{label} -> {file}");
    }
}

#[test]
fn a_route_goes_through_its_callbacks_and_its_views() {
    let facts = app(&[
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  resources :rooms, only: %i[index show destroy]\nend\n",
        ),
        (
            "app/controllers/concerns/locked.rb",
            "module Locked\n  extend ActiveSupport::Concern\n  included do\n    before_action :check_key, except: :index\n  end\n\n  private\n\n  def check_key\n    Key.first\n  end\nend\n",
        ),
        (
            "app/controllers/rooms_controller.rb",
            "class RoomsController < ApplicationController\n  include Locked\n  before_action :set_room, only: :show\n\n  def index\n    @rooms = Room.all\n  end\n\n  def show\n  end\n\n  private\n\n  def set_room\n    @room = Room.find(params[:id])\n  end\nend\n",
        ),
        ("app/models/key.rb", "class Key < ApplicationRecord\nend\n"),
        (
            "app/models/room.rb",
            "class Room < ApplicationRecord\n  has_many :guests\nend\n",
        ),
        (
            "app/models/guest.rb",
            "class Guest < ApplicationRecord\nend\n",
        ),
        (
            "app/helpers/rooms_helper.rb",
            "module RoomsHelper\n  def size_of(room)\n    Scale.new(room)\n  end\nend\n",
        ),
        (
            "app/services/scale.rb",
            "class Scale\n  def initialize(room)\n  end\nend\n",
        ),
        (
            "app/views/rooms/index.html.erb",
            "<%= render @rooms %>\n<div data-controller=\"sort-list\"></div>\n",
        ),
        ("app/views/rooms/_room.html.erb", "<%= size_of(room) %>\n"),
        (
            "app/views/rooms/show.html.erb",
            "<% @room.guests.each do |guest| %><% end %>\n",
        ),
        (
            "app/javascript/controllers/sort_list_controller.js",
            "export default class {}\n",
        ),
    ]);
    check(
        &facts,
        &[
            ("GET /rooms", "app/models/room.rb", "exact"),
            ("GET /rooms", "app/models/key.rb", "none"),
            ("GET /rooms", "app/views/rooms/_room.html.erb", "exact"),
            ("GET /rooms", "app/services/scale.rb", "exact"),
            (
                "GET /rooms",
                "app/javascript/controllers/sort_list_controller.js",
                "exact",
            ),
            ("GET /rooms", "app/models/guest.rb", "none"),
            ("GET /rooms/:id", "app/models/key.rb", "exact"),
            ("GET /rooms/:id", "app/models/guest.rb", "exact"),
            ("GET /rooms/:id", "app/services/scale.rb", "none"),
            // No class has this action: Rails answers with no page.
            ("DELETE /rooms/:id", "app/models/key.rb", "none"),
        ],
    );
}

#[test]
fn the_event_of_a_record_chooses_its_callbacks() {
    let facts = app(&[
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  resources :rooms, only: %i[index create update destroy]\n  post \"seen\", to: \"rooms#seen\"\nend\n",
        ),
        (
            "app/controllers/rooms_controller.rb",
            "class RoomsController < ApplicationController\n  def index\n    Room.all\n  end\n\n  def create\n    Room.create!(name: \"a\")\n  end\n\n  def update\n    room = Room.find(1)\n    room.save\n  end\n\n  def destroy\n    Room.find(1).destroy\n  end\n\n  def seen\n    Room.find(1).see!\n  end\nend\n",
        ),
        (
            "app/models/room.rb",
            "class Room < ApplicationRecord\n  validates_with SizeValidator\n  validates :name, clean: true\n  after_create :greet\n  after_update_commit { Log.new }\n  after_destroy :clear\n\n  def see!\n    unless new_record?\n      save(validate: false)\n    end\n  end\n\n  def greet\n    GreetJob.perform_later(self)\n  end\n\n  def clear\n    Broom.new\n  end\nend\n",
        ),
        (
            "app/validators/size_validator.rb",
            "class SizeValidator < ActiveModel::Validator\n  def validate(record)\n    Ruler.new\n  end\nend\n",
        ),
        (
            "app/validators/clean_validator.rb",
            "class CleanValidator < ActiveModel::EachValidator\nend\n",
        ),
        ("app/services/ruler.rb", "class Ruler\nend\n"),
        ("app/services/log.rb", "class Log\nend\n"),
        ("app/services/broom.rb", "class Broom\nend\n"),
        (
            "app/jobs/greet_job.rb",
            "class GreetJob < ActiveJob::Base\n  def perform(room)\n    Card.new\n  end\nend\n",
        ),
        ("app/services/card.rb", "class Card\nend\n"),
    ]);
    check(
        &facts,
        &[
            // The class names the validator; a list checks no record.
            ("GET /rooms", "app/validators/size_validator.rb", "none"),
            ("POST /rooms", "app/services/ruler.rb", "exact"),
            ("POST /rooms", "app/validators/clean_validator.rb", "exact"),
            ("POST /rooms", "app/services/card.rb", "exact"),
            ("POST /rooms", "app/services/log.rb", "none"),
            ("PATCH /rooms/:id", "app/services/log.rb", "exact"),
            ("PATCH /rooms/:id", "app/services/card.rb", "none"),
            ("DELETE /rooms/:id", "app/services/broom.rb", "exact"),
            ("DELETE /rooms/:id", "app/services/ruler.rb", "none"),
            ("POST /seen", "app/services/log.rb", "exact"),
            ("POST /seen", "app/services/card.rb", "none"),
            ("POST /seen", "app/services/ruler.rb", "none"),
            ("PATCH /rooms/:id", "app/services/ruler.rb", "exact"),
        ],
    );
}

#[test]
fn a_name_alone_is_approximate() {
    let facts = app(&[
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  get \"a\", to: \"rooms#a\"\n  get \"b\", to: \"rooms#b\"\nend\n",
        ),
        (
            "app/controllers/rooms_controller.rb",
            "class RoomsController < ApplicationController\n  def a\n    Finder.call(room)\n  end\n\n  def b\n    unknown.name\n  end\nend\n",
        ),
        (
            "app/services/finder.rb",
            "class Finder\n  def self.call(room)\n    room.guests\n  end\nend\n",
        ),
        (
            "app/models/room.rb",
            "class Room < ApplicationRecord\n  has_many :guests\nend\n",
        ),
        (
            "app/models/guest.rb",
            "class Guest < ApplicationRecord\nend\n",
        ),
    ]);
    check(
        &facts,
        &[
            ("GET /a", "app/services/finder.rb", "exact"),
            ("GET /a", "app/models/guest.rb", "approximate"),
            ("GET /b", "app/models/guest.rb", "none"),
        ],
    );
    assert!(facts.not_followed[0].text.contains("does not name"));
}

/// Two controllers share a method with one name: a view has the method of
/// the one that shows it.
#[test]
fn a_view_has_the_methods_of_its_controller() {
    let controller = |name: &str, class: &str| {
        format!(
            "class {name}Controller < ApplicationController\n  helper_method :state\n\n  def index\n  end\n\n  private\n\n  def state\n    {class}.new\n  end\nend\n"
        )
    };
    let (rooms, desks) = (controller("Rooms", "Open"), controller("Desks", "Shut"));
    let facts = app(&[
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  get \"a\", to: \"rooms#index\"\n  get \"b\", to: \"desks#index\"\nend\n",
        ),
        ("app/controllers/rooms_controller.rb", &rooms),
        ("app/controllers/desks_controller.rb", &desks),
        ("app/views/rooms/index.html.erb", "<%= state %>\n"),
        (
            "app/views/desks/index.html.erb",
            "<%= render \"state\" %>\n",
        ),
        ("app/views/desks/_state.html.erb", "<%= state %>\n"),
        ("app/services/open.rb", "class Open\nend\n"),
        ("app/services/shut.rb", "class Shut\nend\n"),
    ]);
    check(
        &facts,
        &[
            ("GET /a", "app/services/open.rb", "exact"),
            ("GET /a", "app/services/shut.rb", "none"),
            // A partial has the method of the controller of its page.
            ("GET /b", "app/services/shut.rb", "exact"),
            ("GET /b", "app/services/open.rb", "none"),
        ],
    );
}

/// The body of an engine runs one time, when the app starts.
#[test]
fn the_code_that_starts_an_engine_gives_no_address() {
    let facts = read(&[
        (
            "desk.gemspec",
            "Gem::Specification.new do |spec|\n  spec.name = \"desk\"\n  spec.add_dependency \"rails\"\nend\n",
        ),
        (
            "config/routes.rb",
            "Desk::Engine.routes.draw do\n  get \"a\", to: \"rooms#a\"\nend\n",
        ),
        (
            "lib/desk/engine.rb",
            "module Desk\n  class Engine < ::Rails::Engine\n    isolate_namespace Desk\n    config.before_initialize do\n      Desk::Console.new\n    end\n    initializer \"desk.jobs\" do\n      ActiveSupport.on_load(:active_job) { include Desk::Paused }\n      Desk::Clock.new\n    end\n\n    def self.place\n      Desk::Place.new\n    end\n  end\nend\n",
        ),
        ("lib/desk.rb", "module Desk\nend\n"),
        (
            "lib/desk/console.rb",
            "module Desk\n  class Console\n  end\nend\n",
        ),
        (
            "lib/desk/paused.rb",
            "module Desk\n  module Paused\n  end\nend\n",
        ),
        (
            "lib/desk/clock.rb",
            "module Desk\n  class Clock\n  end\nend\n",
        ),
        (
            "lib/desk/place.rb",
            "module Desk\n  class Place\n  end\nend\n",
        ),
        (
            "app/controllers/desk/rooms_controller.rb",
            "module Desk\n  class RoomsController < ActionController::Base\n    def a\n      Desk::Engine.place\n      Desk::Clock.new\n    end\n  end\nend\n",
        ),
    ]);
    check(
        &facts,
        &[
            ("GET /a", "lib/desk/engine.rb", "exact"),
            ("GET /a", "lib/desk/place.rb", "exact"),
            ("GET /a", "lib/desk/clock.rb", "exact"),
            ("GET /a", "lib/desk/console.rb", "none"),
            ("GET /a", "lib/desk/paused.rb", "none"),
        ],
    );
}

/// `super` with no arguments, in each place: in a class, in the middle of
/// an expression, to a module of the class, and from a concern to the class
/// above the one that has it.
#[test]
fn super_runs_the_method_above() {
    let one = |name: &str| (format!("app/services/{name}.rb"), name.to_owned());
    let services: Vec<(String, String)> = ["ink", "pen", "wax", "seal", "cord"]
        .iter()
        .map(|name| {
            let (path, name) = one(name);
            let class = name[..1].to_uppercase() + &name[1..];
            (path, format!("class {class}\nend\n"))
        })
        .collect();
    let mut files = vec![
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  get \"a\", to: \"notes#a\"\n  get \"b\", to: \"notes#b\"\n  get \"c\", to: \"notes#c\"\n  get \"d\", to: \"notes#d\"\n  get \"e\", to: \"lists#d\"\nend\n",
        ),
        (
            "app/controllers/papers_controller.rb",
            "class PapersController < ApplicationController\n  def a\n    Ink.new\n  end\n\n  def b\n    Pen.new\n  end\n\n  def d\n    Seal.new\n  end\nend\n",
        ),
        (
            "app/controllers/concerns/waxed.rb",
            "module Waxed\n  def c\n    Wax.new\n  end\nend\n",
        ),
        (
            "app/controllers/concerns/sealed.rb",
            "module Sealed\n  extend ActiveSupport::Concern\n\n  def d\n    found = super\n    found || Cord.new\n  end\nend\n",
        ),
        (
            "app/controllers/notes_controller.rb",
            "class NotesController < PapersController\n  include Waxed\n  include Sealed\n\n  def a\n    super\n    head :ok\n  end\n\n  def b\n    return head(:ok) unless (note = super || nil)\n  end\n\n  def c\n    super&.name\n  end\nend\n",
        ),
        (
            "app/controllers/lists_controller.rb",
            "class ListsController < ApplicationController\n  include Sealed\nend\n",
        ),
    ];
    files.extend(services.iter().map(|(a, b)| (a.as_str(), b.as_str())));
    check(
        &app(&files),
        &[
            ("GET /a", "app/services/ink.rb", "exact"),
            ("GET /b", "app/services/pen.rb", "exact"),
            ("GET /b", "app/services/ink.rb", "none"),
            ("GET /c", "app/services/wax.rb", "exact"),
            // Another class has the module and nothing above it.
            ("GET /d", "app/services/seal.rb", "approximate"),
            ("GET /d", "app/services/cord.rb", "exact"),
            ("GET /e", "app/services/cord.rb", "exact"),
        ],
    );
}
