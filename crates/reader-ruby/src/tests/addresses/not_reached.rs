//! What an address does not reach (33h): the rules that take away the
//! approximate addresses that never use a file.

use super::{app, check};

#[test]
fn a_partial_that_two_controllers_show_has_the_method_of_each_route() {
    let controller = |name: &str, class: &str| {
        format!(
            "class {name}Controller < ApplicationController\n  helper_method :state\n\n  def index\n  end\n\n  def state\n    {class}.new\n  end\nend\n"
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
        (
            "app/views/rooms/index.html.erb",
            "<%= render \"shared/state\" %>\n",
        ),
        (
            "app/views/desks/index.html.erb",
            "<%= render \"shared/state\" %>\n",
        ),
        ("app/views/shared/_state.html.erb", "<%= state %>\n"),
        ("app/services/open.rb", "class Open\nend\n"),
        ("app/services/shut.rb", "class Shut\nend\n"),
    ]);
    check(
        &facts,
        &[
            ("GET /a", "app/services/open.rb", "exact"),
            ("GET /a", "app/services/shut.rb", "none"),
            ("GET /b", "app/services/shut.rb", "exact"),
            ("GET /b", "app/services/open.rb", "none"),
        ],
    );
}

/// One action makes the record and another one finds it: a `save` of the
/// second one runs no callback of a new record.
#[test]
fn a_save_has_the_record_of_its_own_action() {
    let facts = app(&[
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  resources :rooms, only: %i[create update]\n  post \"any\", to: \"rooms#any\"\nend\n",
        ),
        (
            "app/controllers/rooms_controller.rb",
            "class RoomsController < ApplicationController\n  before_action :set_room, only: :update\n  before_action :any_room, only: :any\n\n  def create\n    @room = Room.new\n    @room.save\n  end\n\n  def update\n    @room.save\n  end\n\n  def any\n    @room.save\n  end\n\n  private\n\n  def set_room\n    @room = Room.find(1)\n  end\n\n  def any_room\n    @room = Room.find_or_initialize_by(name: \"a\")\n  end\nend\n",
        ),
        (
            "app/models/room.rb",
            "class Room < ApplicationRecord\n  after_create { Card.new }\n  after_update { Log.new }\nend\n",
        ),
        ("app/services/card.rb", "class Card\nend\n"),
        ("app/services/log.rb", "class Log\nend\n"),
    ]);
    check(
        &facts,
        &[
            ("POST /rooms", "app/services/card.rb", "exact"),
            ("POST /rooms", "app/services/log.rb", "none"),
            ("PATCH /rooms/:id", "app/services/card.rb", "none"),
            ("PATCH /rooms/:id", "app/services/log.rb", "exact"),
            // The code does not say if the record is new.
            ("POST /any", "app/services/card.rb", "approximate"),
        ],
    );
}

#[test]
fn a_page_has_the_partials_of_its_format() {
    let facts = app(&[
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  resources :rooms, only: %i[show update create]\nend\n",
        ),
        (
            "app/controllers/rooms_controller.rb",
            "class RoomsController < ApplicationController\n  def show\n    @room = Room.find(1)\n  end\n\n  def update\n    respond_to do |format|\n      format.html { redirect_to \"/\" }\n      format.json { render :show }\n    end\n  end\n\n  def create\n    render_to_string partial: \"rooms/room\", formats: :html\n  end\nend\n",
        ),
        (
            "app/models/room.rb",
            "class Room < ApplicationRecord\nend\n",
        ),
        ("app/views/rooms/show.html.erb", "<%= render @room %>\n"),
        ("app/views/rooms/_room.html.erb", "<p>Room</p>\n"),
        ("app/views/rooms/_room.json.jbuilder", "json.id room.id\n"),
    ]);
    check(
        &facts,
        &[
            ("GET /rooms/:id", "app/views/rooms/_room.html.erb", "exact"),
            (
                "GET /rooms/:id",
                "app/views/rooms/_room.json.jbuilder",
                "none",
            ),
            // `show` has no view of JSON.
            ("PATCH /rooms/:id", "app/views/rooms/show.html.erb", "none"),
            ("PATCH /rooms/:id", "app/views/rooms/_room.html.erb", "none"),
            // The code asks for one format.
            ("POST /rooms", "app/views/rooms/_room.html.erb", "exact"),
            ("POST /rooms", "app/views/rooms/_room.json.jbuilder", "none"),
        ],
    );
}

/// A class that the code only names does not run the method that it has too:
/// some code must call it.
#[test]
fn a_class_that_is_only_named_does_not_run() {
    let facts = app(&[
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  get \"a\", to: \"rooms#a\"\n  get \"b\", to: \"rooms#b\"\n  get \"c\", to: \"rooms#c\"\nend\n",
        ),
        (
            "app/controllers/rooms_controller.rb",
            "class RoomsController < ApplicationController\n  def a\n    Finder::LIMIT\n  end\n\n  def b\n    Sources.new.all\n  end\n\n  def c\n    Printer.new.print\n  end\nend\n",
        ),
        (
            "app/services/base.rb",
            "class Base\n  def call\n    raise NotImplementedError\n  end\nend\n",
        ),
        (
            "app/services/finder.rb",
            "class Finder < Base\n  include Words\n\n  LIMIT = 5\n\n  def call\n    Ink.new\n  end\n\n  def load\n    Gem::Preloader.new(1).call\n  end\nend\n",
        ),
        ("app/services/words.rb", "module Words\nend\n"),
        // It takes the same module, and calls an object of its own.
        (
            "app/services/runner.rb",
            "class Runner\n  include Words\n\n  def run(job)\n    job.call\n  end\nend\n",
        ),
        (
            "app/services/sources.rb",
            "class Sources\n  ALL = [Near, Far].freeze\n\n  def all\n    ALL.map { |kind| kind.new.call }\n  end\nend\n",
        ),
        (
            "app/services/near.rb",
            "class Near < Base\n  def call\n    Pen.new\n  end\nend\n",
        ),
        ("app/services/far.rb", "class Far < Base\nend\n"),
        (
            "app/services/sheet.rb",
            "class Sheet\n  def print\n    body\n  end\n\n  def body\n  end\nend\n",
        ),
        (
            "app/services/printer.rb",
            "class Printer < Sheet\n  def body\n    Wax.new\n  end\nend\n",
        ),
        ("app/services/ink.rb", "class Ink\nend\n"),
        ("app/services/pen.rb", "class Pen\nend\n"),
        ("app/services/wax.rb", "class Wax\nend\n"),
    ]);
    check(
        &facts,
        &[
            ("GET /a", "app/services/finder.rb", "exact"),
            ("GET /a", "app/services/ink.rb", "none"),
            // A list of classes, and one of them has the method.
            ("GET /b", "app/services/pen.rb", "approximate"),
            // The class above calls it.
            ("GET /c", "app/services/wax.rb", "approximate"),
        ],
    );
}

/// `becomes!` gives a record of the class that it names, and the callback
/// that runs last says what the action has.
#[test]
fn a_record_that_becomes_another_class_runs_its_callbacks() {
    let facts = app(&[
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  resources :rooms, only: :update\nend\n",
        ),
        (
            "app/controllers/rooms_controller.rb",
            "class RoomsController < ApplicationController\n  before_action :set_room\n  before_action :open_room\n\n  def update\n    @room.update!(name: \"a\")\n  end\n\n  private\n\n  def set_room\n    @room = Room.find(1)\n  end\n\n  def open_room\n    @room = @room.becomes!(OpenRoom)\n  end\nend\n",
        ),
        (
            "app/models/room.rb",
            "class Room < ApplicationRecord\nend\n",
        ),
        (
            "app/models/open_room.rb",
            "class OpenRoom < Room\n  after_save_commit { Card.new }\nend\n",
        ),
        ("app/services/card.rb", "class Card\nend\n"),
    ]);
    check(
        &facts,
        &[("PATCH /rooms/:id", "app/services/card.rb", "approximate")],
    );
}
