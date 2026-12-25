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
