//! The views that Rails finds by a rule (33h): the ones of the class below,
//! and the layout of a rich text.

use super::{app, check};

/// The class above has `update`; the view is the one of the class of the
/// route, when it has one.
#[test]
fn an_action_of_a_class_above_shows_the_views_of_the_class_below() {
    let facts = app(&[
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  resources :rooms, only: :update\n  namespace :api do\n    resources :rooms, only: :update\n  end\nend\n",
        ),
        (
            "app/controllers/rooms_controller.rb",
            "class RoomsController < ApplicationController\n  def update\n    respond_to do |format|\n      format.html { redirect_to \"/\" }\n      format.json { render :show }\n    end\n  end\nend\n",
        ),
        (
            "app/controllers/api/rooms_controller.rb",
            "class Api::RoomsController < RoomsController\nend\n",
        ),
        ("app/views/rooms/show.html.erb", "<p>Room</p>\n"),
        (
            "app/views/api/rooms/show.json.jbuilder",
            "json.partial! \"rooms/room\"\n",
        ),
        ("app/views/rooms/_room.json.jbuilder", "json.id 1\n"),
    ]);
    let (own, below) = ("PATCH /rooms/:id", "PATCH /api/rooms/:id");
    check(
        &facts,
        &[
            (below, "app/views/api/rooms/show.json.jbuilder", "exact"),
            (below, "app/views/rooms/_room.json.jbuilder", "exact"),
            (below, "app/views/rooms/show.html.erb", "none"),
            (own, "app/views/api/rooms/show.json.jbuilder", "none"),
            (own, "app/views/rooms/_room.json.jbuilder", "none"),
        ],
    );
}

#[test]
fn a_rich_text_has_its_layout() {
    let facts = app(&[
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  resources :notes, only: %i[index show edit new]\nend\n",
        ),
        (
            "app/controllers/notes_controller.rb",
            "class NotesController < ApplicationController\n  def index\n    render json: Note.find(1).body.to_s\n  end\n\n  def show\n    @note = Note.find(1)\n  end\n\n  def edit\n    @note = Note.find(1)\n  end\n\n  def new\n    render json: Note.find(1).body.to_plain_text\n  end\nend\n",
        ),
        (
            "app/models/note.rb",
            "class Note < ApplicationRecord\n  has_rich_text :body\nend\n",
        ),
        ("app/views/notes/show.html.erb", "<%= @note.body %>\n"),
        ("app/views/notes/edit.html.erb", "<%= @note.title %>\n"),
        (
            "app/views/layouts/action_text/contents/_content.html.erb",
            "<div><%= yield %></div>\n",
        ),
    ]);
    let layout = "app/views/layouts/action_text/contents/_content.html.erb";
    check(
        &facts,
        &[
            ("GET /notes", layout, "exact"),
            ("GET /notes/:id", layout, "exact"),
            ("GET /notes/:id/edit", layout, "none"),
            ("GET /notes/new", layout, "none"),
        ],
    );
}

/// `show` always redirects or gives data; `edit` can show its view.
#[test]
fn an_action_that_always_redirects_or_gives_data_has_no_view() {
    for answer in ["redirect_to \"/\"", "render json: Room.new"] {
        let code = format!(
            "class RoomsController < ApplicationController\n  def show\n    {answer}\n  end\n\n  def edit\n    redirect_to \"/\" if closed?\n  end\nend\n"
        );
        let facts = app(&[
            (
                "config/routes.rb",
                "Rails.application.routes.draw do\n  resources :rooms, only: %i[show edit]\nend\n",
            ),
            ("app/controllers/rooms_controller.rb", &code),
            ("app/views/rooms/show.html.erb", "<p>Room</p>\n"),
            ("app/views/rooms/edit.html.erb", "<p>Room</p>\n"),
            ("app/views/layouts/application.html.erb", "<%= yield %>\n"),
        ]);
        let layout = "app/views/layouts/application.html.erb";
        check(
            &facts,
            &[
                ("GET /rooms/:id", "app/views/rooms/show.html.erb", "none"),
                ("GET /rooms/:id", layout, "none"),
                (
                    "GET /rooms/:id/edit",
                    "app/views/rooms/edit.html.erb",
                    "exact",
                ),
                ("GET /rooms/:id/edit", layout, "exact"),
            ],
        );
    }
}

/// The view that JSON names is not the one of the page.
#[test]
fn a_view_for_data_keeps_the_view_of_the_page() {
    let facts = app(&[
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  resources :rooms, only: :show\nend\n",
        ),
        (
            "app/controllers/rooms_controller.rb",
            "class RoomsController < ApplicationController\n  def show\n    respond_to do |format|\n      format.html\n      format.json { render \"rooms/one\" }\n    end\n  end\nend\n",
        ),
        ("app/views/rooms/show.html.erb", "<p>Room</p>\n"),
        ("app/views/rooms/one.json.jbuilder", "json.id 1\n"),
    ]);
    let address = "GET /rooms/:id";
    check(
        &facts,
        &[
            (address, "app/views/rooms/show.html.erb", "exact"),
            (address, "app/views/rooms/one.json.jbuilder", "exact"),
        ],
    );
}

/// Two actions show one view, and only one of them has the layout.
#[test]
fn a_call_or_a_class_can_leave_the_layout_out() {
    let facts = app(&[
        (
            "config/routes.rb",
            "Rails.application.routes.draw do\n  resources :rooms, only: %i[index show edit new]\n  resources :notes, only: %i[index show]\nend\n",
        ),
        (
            "app/controllers/rooms_controller.rb",
            "class RoomsController < ApplicationController\n  def index\n    respond_to do |format|\n      format.html { render layout: false }\n    end\n  end\n\n  def show\n  end\n\n  def edit\n    render :show, layout: false\n  end\n\n  def new\n    render :show, layout: \"wide\"\n  end\nend\n",
        ),
        (
            "app/controllers/notes_controller.rb",
            "class NotesController < ApplicationController\n  layout false, only: :index\n\n  def index\n  end\n\n  def show\n  end\nend\n",
        ),
        ("app/views/rooms/index.html.erb", "<p>Rooms</p>\n"),
        ("app/views/rooms/show.html.erb", "<p>Room</p>\n"),
        ("app/views/notes/index.html.erb", "<p>Notes</p>\n"),
        ("app/views/notes/show.html.erb", "<p>Note</p>\n"),
        ("app/views/layouts/application.html.erb", "<%= yield %>\n"),
        ("app/views/layouts/wide.html.erb", "<%= yield %>\n"),
    ]);
    let layout = "app/views/layouts/application.html.erb";
    let show = "app/views/rooms/show.html.erb";
    check(
        &facts,
        &[
            ("GET /rooms", "app/views/rooms/index.html.erb", "exact"),
            ("GET /rooms", layout, "none"),
            ("GET /rooms/:id", layout, "exact"),
            ("GET /rooms/:id/edit", show, "exact"),
            ("GET /rooms/:id/edit", layout, "none"),
            ("GET /rooms/new", show, "exact"),
            ("GET /rooms/new", layout, "none"),
            ("GET /rooms/new", "app/views/layouts/wide.html.erb", "exact"),
            ("GET /notes", "app/views/notes/index.html.erb", "exact"),
            ("GET /notes", layout, "none"),
            ("GET /notes/:id", layout, "exact"),
        ],
    );
}
