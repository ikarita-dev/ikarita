//! A check that a class skips does not run (33h): each usual form of the
//! skip, and the check that still runs beside it. `check_key` is the only
//! code that uses `key.rb`.

use super::{app, way};

/// The module with the check, and its methods that skip it.
const SIGN_IN: &str = "module SignIn
  extend ActiveSupport::Concern

  included do
    before_action :check_key
  end

  class_methods do
    def allow_all(**options)
      skip_before_action :check_key, **options
    end

    def allow_guests(**options)
      allow_all **options
      before_action :find_guest, **options
    end

    def allow_lists
      skip_before_action :check_key, only: :index
    end
  end

  private

  def check_key
    Key.first
  end

  def find_guest
  end
end
";

/// How `GET /rooms` and `GET /rooms/:id` reach the check, with this code in
/// the class of the rooms, below `ApplicationController` with `base`.
fn ways(base: &str, rooms: &str, more: &[(&str, &str)]) -> (&'static str, &'static str) {
    let base = format!("class ApplicationController < ActionController::Base\n{base}\nend\n");
    let rooms = format!(
        "{rooms}\n\n  def index\n    head :ok\n  end\n\n  def show\n    head :ok\n  end\nend\n"
    );
    let mut files = vec![
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  resources :rooms, only: %i[index show]\nend\n",
        ),
        ("app/controllers/concerns/sign_in.rb", SIGN_IN),
        ("app/controllers/application_controller.rb", &base),
        ("app/controllers/rooms_controller.rb", &rooms),
        ("app/models/key.rb", "class Key < ApplicationRecord\nend\n"),
    ];
    files.extend(more);
    let facts = app(&files);
    let to = |label| way(&facts, label, "app/models/key.rb");
    (to("GET /rooms"), to("GET /rooms/:id"))
}

fn check(rooms: &str, expected: (&str, &str)) {
    let class = format!("class RoomsController < ApplicationController\n{rooms}");
    assert_eq!(ways("  include SignIn", &class, &[]), expected, "{rooms}");
}

#[test]
fn a_skip_with_no_options_is_for_each_action() {
    check("", ("exact", "exact"));
    check("  skip_before_action :check_key", ("none", "none"));
    check("  allow_all", ("none", "none"));
    check("  allow_all()", ("none", "none"));
    check("  allow_all only: :index", ("none", "exact"));
}

/// `allow_guests` calls `allow_all` of the same module.
#[test]
fn a_method_of_the_class_can_call_another_one_that_skips() {
    check("  allow_guests", ("none", "none"));
    check("  allow_guests only: :show", ("exact", "none"));
}

#[test]
fn a_skip_in_a_method_keeps_its_own_actions() {
    check("  allow_lists", ("none", "exact"));
}

#[test]
fn a_controller_has_the_skip_of_the_one_above() {
    let open = [(
        "app/controllers/open_controller.rb",
        "class OpenController < ApplicationController\n  allow_all\nend\n",
    )];
    let below = |own: &str| {
        let class = format!("class RoomsController < OpenController\n{own}");
        ways("  include SignIn", &class, &open)
    };
    assert_eq!(below(""), ("none", "none"));
    // The module of the class above does not run again.
    assert_eq!(below("  include SignIn"), ("none", "none"));
    assert_eq!(
        below("  before_action :check_key, only: :show"),
        ("none", "exact")
    );
}

#[test]
fn a_module_that_skips_comes_after_the_one_with_the_check() {
    let open = [(
        "app/controllers/concerns/open_rooms.rb",
        "module OpenRooms\n  extend ActiveSupport::Concern\n  included do\n    skip_before_action :check_key\n  end\nend\n",
    )];
    let class =
        "class RoomsController < ApplicationController\n  include SignIn\n  include OpenRooms";
    assert_eq!(ways("", class, &open), ("none", "none"));
    let class = "class RoomsController < ApplicationController\n  include OpenRooms, SignIn";
    assert_eq!(ways("", class, &open), ("none", "none"));
}

/// Rails keeps only the last `before_action` with the same name.
#[test]
fn the_last_callback_with_a_name_wins() {
    check("  before_action :check_key, only: :show", ("none", "exact"));
    check(
        "  prepend_before_action :check_key, only: :show",
        ("none", "exact"),
    );
    check(
        "  skip_before_action :check_key\n  prepend_before_action :check_key, only: :show",
        ("none", "exact"),
    );
    // A skip of another kind takes nothing away.
    check("  skip_after_action :check_key", ("exact", "exact"));
}

#[test]
fn a_list_of_actions_can_have_a_name() {
    check(
        "  OPEN = %i[index].freeze\n  skip_before_action :check_key, only: OPEN",
        ("none", "exact"),
    );
    // The map does not know this list: the check runs perhaps.
    check(
        "  skip_before_action :check_key, only: Lists::OPEN",
        ("approximate", "approximate"),
    );
}

#[test]
fn a_block_gives_its_options_to_each_callback_in_it() {
    check(
        "  with_options only: :index do\n    skip_before_action :check_key\n  end",
        ("none", "exact"),
    );
}

/// The older form of a module.
#[test]
fn a_module_adds_a_check_when_a_class_includes_it() {
    let old = [(
        "app/controllers/concerns/old_check.rb",
        "module OldCheck\n  def self.included(base)\n    base.before_action :check_old, only: :index\n  end\n\n  private\n\n  def check_old\n    Key.first\n  end\nend\n",
    )];
    let class = "class RoomsController < ApplicationController\n  include OldCheck";
    assert_eq!(ways("", class, &old), ("exact", "none"));
}

/// `LoginError < StandardError` before the controller is not its class.
#[test]
fn a_class_of_an_error_in_the_file_does_not_hide_the_layout() {
    let facts = app(&[
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  resources :rooms, only: :index\nend\n",
        ),
        (
            "app/controllers/rooms_controller.rb",
            "class RoomError < StandardError; end\n\nclass RoomsController < ApplicationController\n  def index\n    if !Room.first\n      redirect_to \"/\"\n    end\n  end\nend\n",
        ),
        (
            "app/models/room.rb",
            "class Room < ApplicationRecord\nend\n",
        ),
        ("app/models/key.rb", "class Key < ApplicationRecord\nend\n"),
        ("app/views/rooms/index.html.erb", "<p>Rooms</p>\n"),
        (
            "app/views/layouts/application.html.erb",
            "<%= Key.count %>\n",
        ),
    ]);
    for file in ["app/views/rooms/index.html.erb", "app/models/key.rb"] {
        assert_eq!(way(&facts, "GET /rooms", file), "exact", "{file}");
    }
}
