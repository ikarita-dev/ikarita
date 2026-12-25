//! The path of a request in a Rails app (33f), on small apps in memory.

use ikarita_model::{FactKind, Facts, Station, UsesTarget};

use super::read;

/// A bookings app with the forms that most apps have.
const APP: &[(&str, &str)] = &[
    (
        "Gemfile",
        "gem \"rails\"\ngem \"pg\"\ngem \"importmap-rails\"\n",
    ),
    (
        "config/application.rb",
        "module Desk\n  class Application < Rails::Application\n  end\nend\n",
    ),
    (
        "config/database.yml",
        "production:\n  adapter: postgresql\n",
    ),
    (
        "config/environments/production.rb",
        "Rails.application.configure do\n  config.action_mailer.delivery_method = :smtp\nend\n",
    ),
    (
        "config/environments/development.rb",
        "Rails.application.configure do\n  config.action_mailer.delivery_method = :letter_opener\nend\n",
    ),
    (
        "config/routes.rb",
        "Rails.application.routes.draw do\n  resources :rooms, only: %i[index show]\n  namespace :admin do\n    resources :people, only: :index\n  end\nend\n",
    ),
    (
        "app/controllers/application_controller.rb",
        "class ApplicationController < ActionController::Base\nend\n",
    ),
    (
        "app/controllers/rooms_controller.rb",
        "class RoomsController < ApplicationController\n  def index\n    @rooms = Room.all\n  end\n\n  def show\n    render :detail\n  end\nend\n",
    ),
    (
        "app/controllers/admin/people_controller.rb",
        "module Admin\n  class PeopleController < ApplicationController\n    def index\n      @people = Person.all\n    end\n  end\nend\n",
    ),
    (
        "app/models/application_record.rb",
        "class ApplicationRecord < ActiveRecord::Base\n  primary_abstract_class\nend\n",
    ),
    (
        "app/models/room.rb",
        "class Room < ApplicationRecord\nend\n",
    ),
    ("app/models/suite.rb", "class Suite < Room\nend\n"),
    (
        "app/models/person.rb",
        "class Person < ApplicationRecord\n  self.table_name = \"desk_people\"\nend\n",
    ),
    (
        "app/models/ghost.rb",
        "class Ghost < ApplicationRecord\nend\n",
    ),
    ("app/models/price.rb", "class Price\nend\n"),
    (
        "app/models/admin/note.rb",
        "module Admin\n  class Note < ApplicationRecord\n  end\nend\n",
    ),
    (
        "app/mailers/application_mailer.rb",
        "class ApplicationMailer < ActionMailer::Base\nend\n",
    ),
    (
        "app/mailers/room_mailer.rb",
        "class RoomMailer < ApplicationMailer\n  def booked\n    mail to: \"x\"\n  end\nend\n",
    ),
    (
        "app/views/layouts/application.html.erb",
        "<%= javascript_importmap_tags %>\n<%= yield %>\n",
    ),
    (
        "app/views/rooms/index.html.erb",
        "<%= render \"shared/empty\" %>\n",
    ),
    ("app/views/rooms/detail.html.erb", "<p>room</p>\n"),
    ("app/views/shared/_empty.html.erb", "<p>none</p>\n"),
    ("app/views/admin/people/index.html.erb", "<p>people</p>\n"),
    ("app/views/room_mailer/booked.html.erb", "<p>booked</p>\n"),
    ("app/javascript/application.js", "import \"controllers\"\n"),
    (
        "config/importmap.rb",
        "pin \"application\"\npin_all_from \"app/javascript/controllers\", under: \"controllers\"\n",
    ),
    (
        "db/schema.rb",
        "ActiveRecord::Schema[8.0].define(version: 1) do\n  create_table \"rooms\" do |t|\n  end\n  create_table \"admin_notes\" do |t|\n  end\nend\n",
    ),
];

/// The app, with some files in the place of others or left out (`""`).
fn app(other: &[(&'static str, &'static str)]) -> Facts {
    let mut files: Vec<(&str, &str)> = APP
        .iter()
        .filter(|(path, _)| other.iter().all(|(own, _)| own != path))
        .copied()
        .collect();
    files.extend(other.iter().filter(|(_, text)| !text.is_empty()));
    read(&files)
}

fn stations(facts: &Facts) -> Vec<(Station, &str)> {
    let mut found: Vec<(Station, &str)> = facts
        .parts
        .iter()
        .flat_map(|part| part.stations.iter().map(|own| (*own, part.name.as_str())))
        .collect();
    found.sort_unstable();
    found
}

/// The ends of the lines of one fact, by their paths.
fn lines(facts: &Facts, fact: FactKind) -> Vec<(&str, &str)> {
    let path = |name: &'_ str| name.split_once(':').map_or(0, |(kind, _)| kind.len() + 1);
    facts
        .uses
        .iter()
        .filter(|used| used.fact == fact)
        .map(|used| {
            let UsesTarget::Part(to) = &used.target else {
                panic!("a shared name");
            };
            let (from, to) = (used.from.as_str(), to.as_str());
            (&from[path(from)..], &to[path(to)..])
        })
        .collect()
}

fn tables(facts: &Facts) -> Vec<(&str, &str)> {
    let own = facts.tables.iter();
    let mut found: Vec<(&str, &str)> = own
        .map(|fact| (fact.from.path.as_str(), fact.table.as_str()))
        .collect();
    found.dedup();
    found
}

/// The variants of the package of the e-mails.
fn mail(facts: &Facts) -> Vec<&str> {
    let mut own = facts.packages.iter();
    let found = own.find(|fact| fact.name == "actionmailer");
    let variants = found.map_or(&[][..], |fact| &fact.variants);
    variants.iter().map(String::as_str).collect()
}

#[test]
fn each_station_has_its_part() {
    let facts = app(&[]);
    let own: Vec<Station> = stations(&facts).iter().map(|(own, _)| *own).collect();
    // The core gives the station of the browser to `app/javascript`.
    assert_eq!(
        own,
        [
            Station::WayIn,
            Station::Answer,
            Station::Data,
            Station::Page
        ],
        "{:?}",
        stations(&facts)
    );
    let shown: Vec<&str> = facts.shown.iter().map(|own| own.path.as_str()).collect();
    assert_eq!(shown, ["app/javascript/application.js"]);
}

#[test]
fn the_lines_follow_the_request() {
    let facts = app(&[]);
    assert_eq!(
        lines(&facts, FactKind::RunsRoute),
        [
            (
                "config/routes.rb",
                "app/controllers/admin/people_controller.rb"
            ),
            ("config/routes.rb", "app/controllers/rooms_controller.rb"),
        ]
    );
    // `index` shows its default view; `show` names another one.
    assert_eq!(
        lines(&facts, FactKind::ShowsPage),
        [
            (
                "app/controllers/admin/people_controller.rb",
                "app/views/admin/people"
            ),
            ("app/controllers/rooms_controller.rb", "app/views/rooms"),
        ]
    );
    let included = lines(&facts, FactKind::IncludesTemplate);
    assert!(included.contains(&("app/views/rooms", "app/views/shared")));
    assert!(included.contains(&("app/views/rooms", "app/views/layouts")));
    assert_eq!(
        lines(&facts, FactKind::SendsMail),
        [("app/mailers/room_mailer.rb", "app/views/room_mailer")]
    );
}

#[test]
fn a_table_needs_a_proof() {
    // `Ghost` is in no schema and `Price` is no record; `Suite` is a kind
    // of room; the module of `Note` is the start of the name of its table.
    assert_eq!(
        tables(&app(&[])),
        [
            ("app/models/admin/note.rb", "admin_notes"),
            ("app/models/person.rb", "desk_people"),
            ("app/models/room.rb", "rooms"),
            ("app/models/suite.rb", "rooms"),
        ]
    );
    // Two tables have a name that fits: nothing is certain.
    let two = "create_table \"notes\"\ncreate_table \"admin_notes\"\n";
    assert_eq!(
        tables(&app(&[("db/schema.rb", two)])),
        [("app/models/person.rb", "desk_people")]
    );
    // A schema of SQL, and the name of a table that is not a fixed text.
    let facts = app(&[
        ("db/schema.rb", ""),
        ("db/structure.sql", "CREATE TABLE public.rooms (\n);\n"),
        (
            "app/models/person.rb",
            "class Person < ApplicationRecord\n  self.table_name = NAME\nend\n",
        ),
    ]);
    assert_eq!(
        tables(&facts),
        [
            ("app/models/room.rb", "rooms"),
            ("app/models/suite.rb", "rooms")
        ]
    );
}

#[test]
fn only_the_settings_of_production_say_how_e_mails_go() {
    const PRODUCTION: &str = "config/environments/production.rb";
    assert_eq!(mail(&app(&[])), ["smtp"]);
    assert!(mail(&app(&[(PRODUCTION, "")])).is_empty());
    let named = "config.action_mailer.smtp_settings = {}\nconfig.action_mailer.delivery_method = :postmark\n";
    assert_eq!(mail(&app(&[(PRODUCTION, named)])), ["postmark"]);
    let server = (
        "config/initializers/email.rb",
        "ActionMailer::Base.smtp_settings = {}\n",
    );
    assert_eq!(mail(&app(&[(PRODUCTION, ""), server])), ["smtp"]);
}

#[test]
fn an_app_with_no_pages_has_no_page_and_no_browser() {
    let api: Vec<(&str, &str)> = APP
        .iter()
        .filter(|(path, _)| !path.starts_with("app/views") && !path.starts_with("app/javascript"))
        .copied()
        .collect();
    let facts = read(&api);
    let own: Vec<Station> = stations(&facts).iter().map(|(own, _)| *own).collect();
    assert_eq!(own, [Station::WayIn, Station::Answer, Station::Data]);
}

#[test]
fn an_app_whose_routes_no_controller_answers_has_no_station() {
    let engine = "Rails.application.routes.draw do\n  mount Other::Engine => \"/other\"\nend\n";
    assert!(stations(&app(&[("config/routes.rb", engine)])).is_empty());
}

#[test]
fn a_helper_that_reads_a_setting_of_the_e_mails_sends_none() {
    let helper = (
        "app/helpers/links_helper.rb",
        "module LinksHelper\n  def options = ActionMailer::Base.default_url_options\nend\n",
    );
    let facts = app(&[helper]);
    let mut own = facts.packages.iter();
    assert!(own.any(|fact| fact.name == "actionmailer"));
    let from_helper = |fact: &&ikarita_model::PackageFact| fact.place.path.contains("helpers");
    assert_eq!(facts.packages.iter().find(from_helper), None);
}
