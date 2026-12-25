//! The code that a route finds by its place (33h): in an engine, and above
//! the class with `super`.

use super::{app, check, read};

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

/// Ruby looks for the class above from outside the new class, so a class can
/// have the last name of the class above it.
#[test]
fn a_class_below_one_with_the_same_name_has_its_actions() {
    let rooms = |name: &str| format!("class {name}\n  def index\n    Ink.new\n  end\nend\n");
    let facts = app(&[
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  get \"a\", to: \"api/rooms#index\"\n  get \"b\", to: \"api/desks#index\"\n  get \"c\", to: \"api/lamps#index\"\nend\n",
        ),
        (
            "app/controllers/rooms_controller.rb",
            &rooms("RoomsController < ApplicationController"),
        ),
        (
            "app/controllers/api/rooms_controller.rb",
            "class Api::RoomsController < RoomsController\nend\n",
        ),
        (
            "app/controllers/base_controller.rb",
            &rooms("BaseController < ApplicationController"),
        ),
        (
            "app/controllers/api/base_controller.rb",
            "class Api::BaseController < ApplicationController\n  def index\n    Pen.new\n  end\nend\n",
        ),
        // `Api` is not around the first one, and it is around the second.
        (
            "app/controllers/api/desks_controller.rb",
            "class Api::DesksController < BaseController\nend\n",
        ),
        (
            "app/controllers/api/lamps_controller.rb",
            "module Api\n  class LampsController < BaseController\n  end\nend\n",
        ),
        ("app/services/ink.rb", "class Ink\nend\n"),
        ("app/services/pen.rb", "class Pen\nend\n"),
    ]);
    check(
        &facts,
        &[
            ("GET /a", "app/services/ink.rb", "exact"),
            ("GET /b", "app/services/ink.rb", "exact"),
            ("GET /b", "app/services/pen.rb", "none"),
            ("GET /c", "app/services/pen.rb", "exact"),
            ("GET /c", "app/services/ink.rb", "none"),
        ],
    );
}

/// A gem has `current_user`, and one class below has its own: the pages of
/// the other classes do not run it for sure.
#[test]
fn a_method_of_a_class_below_is_approximate() {
    let facts = app(&[
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  get \"a\", to: \"rooms#index\"\n  get \"b\", to: \"desks#index\"\nend\n",
        ),
        (
            "app/controllers/application_controller.rb",
            "class ApplicationController < ActionController::Base\n  include Signed\n\n  def account\n    current_user\n  end\n\n  def sign\n    Wax.new\n  end\nend\n",
        ),
        // A module with one class: that class has the method.
        (
            "app/controllers/concerns/signed.rb",
            "module Signed\n  def signed\n    sign\n  end\nend\n",
        ),
        (
            "app/controllers/rooms_controller.rb",
            "class RoomsController < ApplicationController\n  def index\n    account\n    signed\n  end\nend\n",
        ),
        (
            "app/controllers/desks_controller.rb",
            "class DesksController < ApplicationController\n  def index\n  end\n\n  def current_user\n    Ink.new\n  end\nend\n",
        ),
        ("app/services/ink.rb", "class Ink\nend\n"),
        ("app/services/wax.rb", "class Wax\nend\n"),
    ]);
    check(
        &facts,
        &[
            ("GET /a", "app/services/ink.rb", "approximate"),
            ("GET /a", "app/services/wax.rb", "exact"),
        ],
    );
}

/// `validates :short_id` names a value, and `Rails.configuration` names the
/// module of the framework, not the file of the app that opens it.
#[test]
fn a_value_and_a_module_of_a_gem_are_not_a_class_of_the_app() {
    let facts = app(&[
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  resources :repairs, only: :update\nend\n",
        ),
        (
            "app/controllers/repairs_controller.rb",
            "class RepairsController < ApplicationController\n  def update\n    Repair.find(params[:id]).update!(state: Rails.configuration.x.state)\n    Tools.clean\n    head :ok\n  end\nend\n",
        ),
        (
            "app/models/repair.rb",
            "class Repair < ApplicationRecord\n  validates :short_id, presence: true\n  validates_with PriceValidator\nend\n",
        ),
        (
            "app/models/short_id.rb",
            "class ShortId\n  def make\n  end\nend\n",
        ),
        (
            "app/validators/price_validator.rb",
            "class PriceValidator < ActiveModel::Validator\n  def validate(record)\n  end\nend\n",
        ),
        (
            "lib/rails/engine_extensions.rb",
            "module Rails\n  module EngineExtensions\n    def run\n    end\n  end\nend\n",
        ),
        (
            "lib/clean/all.rb",
            "module Tools\n  def self.clean\n  end\n\n  class Broom\n  end\nend\n",
        ),
    ]);
    let route = "PATCH /repairs/:id";
    check(
        &facts,
        &[
            (route, "app/validators/price_validator.rb", "exact"),
            (route, "app/models/short_id.rb", "none"),
            (route, "lib/rails/engine_extensions.rb", "none"),
            (route, "lib/clean/all.rb", "exact"),
        ],
    );
}
