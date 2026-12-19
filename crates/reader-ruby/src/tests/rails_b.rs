//! The whole reader on the routes, views and associations of a Rails app
//! and an engine in memory (27e, release B).

use ikarita_model::{Facts, PartFact};

use super::{part, read};

const APP: &[(&str, &str)] = &[
    (
        "web/Gemfile",
        "gem \"rails\"\ngem \"accounts\", path: \"../gems/accounts\"\n",
    ),
    (
        "web/config/application.rb",
        "module Web\n  class Application < Rails::Application\n  end\nend\n",
    ),
    (
        "web/config/initializers/inflections.rb",
        "ActiveSupport::Inflector.inflections(:en) do |inflect|\n  inflect.irregular \"campus\", \"campuses\"\n  inflect.human(/_cnt$/i, \"_count\")\nend\n",
    ),
    (
        "web/config/routes.rb",
        "Rails.application.routes.draw do\n  root \"pages#home\"\n  resources :orders, only: [:index, :show] do\n    resources :line_items, only: :create\n  end\n  resources :campuses, only: :index\n  namespace :admin do\n    resources :reports, only: :index\n  end\n  get \"up\" => \"rails/health#show\"\n  devise_for :users\n  mount Accounts::Engine => \"/accounts\"\n  mount Sidekiq::Web => \"/jobs\"\n  draw :api\nend\n",
    ),
    (
        "web/config/routes/api.rb",
        "namespace :api do\n  get \"status\", to: \"status#show\"\nend\n",
    ),
    (
        "web/app/controllers/pages_controller.rb",
        "class PagesController < ApplicationController\n  def home; end\nend\n",
    ),
    (
        "web/app/controllers/orders_controller.rb",
        "class OrdersController < ApplicationController\n  def index; end\n\n  def show; end\nend\n",
    ),
    (
        "web/app/controllers/line_items_controller.rb",
        "class LineItemsController < ApplicationController\nend\n",
    ),
    (
        "web/app/controllers/campuses_controller.rb",
        "class CampusesController < ApplicationController\n  def index; end\nend\n",
    ),
    (
        "web/app/controllers/admin/reports_controller.rb",
        "module Admin\n  class ReportsController < ApplicationController\n    def index; end\n  end\nend\n",
    ),
    (
        "web/app/controllers/api/status_controller.rb",
        "class Api::StatusController < ApplicationController\n  def show; end\nend\n",
    ),
    ("web/app/views/orders/index.html.erb", "<h1>Orders</h1>\n"),
    ("web/app/views/orders/_row.html.erb", "<tr></tr>\n"),
    (
        "web/app/views/layouts/application.html.erb",
        "<html></html>\n",
    ),
    (
        "web/app/models/order.rb",
        "class Order < ApplicationRecord\n  belongs_to :customer\n  has_many :line_items\n  belongs_to :campus\n  belongs_to :owner, polymorphic: true\n  has_one :invoice, class_name: \"Billing::Invoice\"\nend\n",
    ),
    (
        "web/app/models/customer.rb",
        "class Customer < ApplicationRecord\nend\n",
    ),
    (
        "web/app/models/line_item.rb",
        "class LineItem < ApplicationRecord\n  belongs_to :order\nend\n",
    ),
    (
        "web/app/models/campus.rb",
        "class Campus < ApplicationRecord\nend\n",
    ),
    (
        "web/app/models/billing/invoice.rb",
        "module Billing\n  class Invoice < ApplicationRecord\n  end\nend\n",
    ),
    (
        "gems/accounts/accounts.gemspec",
        "Gem::Specification.new do |s|\n  s.name = \"accounts\"\nend\n",
    ),
    (
        "gems/accounts/lib/accounts/engine.rb",
        "module Accounts\n  class Engine < ::Rails::Engine\n    isolate_namespace Accounts\n  end\nend\n",
    ),
    (
        "gems/accounts/config/routes.rb",
        "Accounts::Engine.routes.draw do\n  resources :sessions, only: :new\nend\n",
    ),
    (
        "gems/accounts/app/controllers/accounts/sessions_controller.rb",
        "module Accounts\n  class SessionsController < ActionController::Base\n    def new; end\n  end\nend\n",
    ),
];

/// The entry points of a part as `label @ line`.
fn points(part: &PartFact) -> Vec<String> {
    part.entry_points
        .iter()
        .map(|e| format!("{} @ {}", e.label, e.place.line.unwrap_or(0)))
        .collect()
}

fn entries(facts: &Facts, text: &str) -> Vec<String> {
    facts
        .not_looked_for
        .iter()
        .filter(|e| e.text == text)
        .filter_map(|e| e.place.as_ref())
        .map(|p| format!("{}:{}", p.path, p.line.unwrap_or(0)))
        .collect()
}

#[test]
fn the_routes_are_entry_points_of_their_controller_files() {
    let facts = read(APP);
    let orders = part(&facts, "ruby-file:web/app/controllers/orders_controller.rb");
    assert_eq!(points(orders), ["GET /orders @ 2", "GET /orders/:id @ 4"]);
    assert!(
        orders
            .entry_points
            .iter()
            .all(|e| e.pattern == "rails-route")
    );
    assert_eq!(
        points(part(
            &facts,
            "ruby-file:web/app/controllers/pages_controller.rb"
        )),
        ["GET / @ 2"]
    );
    // No `def create`: the line of the class.
    assert_eq!(
        points(part(
            &facts,
            "ruby-file:web/app/controllers/line_items_controller.rb"
        )),
        ["POST /orders/:order_id/line_items @ 1"]
    );
    assert_eq!(
        points(part(
            &facts,
            "ruby-file:web/app/controllers/admin/reports_controller.rb"
        )),
        ["GET /admin/reports @ 3"]
    );
    assert_eq!(
        points(part(
            &facts,
            "ruby-file:web/app/controllers/api/status_controller.rb"
        )),
        ["GET /api/status @ 2"]
    );
    assert_eq!(
        points(part(
            &facts,
            "ruby-file:web/app/controllers/campuses_controller.rb"
        )),
        ["GET /campuses @ 2"]
    );
    assert_eq!(
        points(part(
            &facts,
            "ruby-file:gems/accounts/app/controllers/accounts/sessions_controller.rb"
        )),
        ["GET /sessions/new @ 3"]
    );
    // The mount of the engine of the repository is on the engine App; the
    // mount of a gem is on the Rails app, at its line.
    assert_eq!(
        points(part(&facts, "ruby-app:gems/accounts")),
        ["ANY /accounts/* @ 2"]
    );
    assert_eq!(points(part(&facts, "ruby-app:web")), ["ANY /jobs/* @ 13"]);
    assert_eq!(
        entries(&facts, "routes whose controller is not on the map"),
        ["web/config/routes.rb:10"]
    );
    assert_eq!(
        entries(&facts, "routes that a gem adds with a method"),
        ["web/config/routes.rb:11"]
    );
    assert_eq!(
        entries(&facts, "inflection rules that the map cannot read"),
        ["web/config/initializers/inflections.rb:3"]
    );
}

#[test]
fn the_views_are_pages_and_the_associations_are_lines() {
    let facts = read(APP);
    let orders = part(&facts, "ruby-file:web/app/controllers/orders_controller.rb");
    let pages: Vec<(&str, &str)> = orders
        .pages
        .iter()
        .map(|p| (p.label.as_str(), p.pattern.as_str()))
        .collect();
    assert_eq!(pages, [("orders/index.html.erb", "rails-view")]);
    let lines: Vec<(String, Option<String>)> = facts
        .uses
        .iter()
        .filter(|u| u.from.as_str().ends_with("models/order.rb"))
        .map(|u| {
            let ikarita_model::UsesTarget::Part(to) = &u.target else {
                panic!("a shared name");
            };
            (to.as_str().to_owned(), u.name.clone())
        })
        .collect();
    let line = |to: &str, name: &str| {
        (
            format!("ruby-file:web/app/models/{to}"),
            Some(name.to_owned()),
        )
    };
    assert_eq!(
        lines,
        [
            line("billing/invoice.rb", "has_one :invoice"),
            line("campus.rb", "belongs_to :campus"),
            line("customer.rb", "belongs_to :customer"),
            line("line_item.rb", "has_many :line_items"),
        ]
    );
    assert!(
        facts
            .uses
            .iter()
            .any(|u| u.from.as_str().ends_with("line_item.rb")
                && u.name.as_deref() == Some("belongs_to :order"))
    );
}

/// The app with the routes of `routes`, and the files of `more`.
fn with(routes: &'static str, more: &[(&'static str, &'static str)]) -> Facts {
    let mut files: Vec<(&str, &str)> = APP
        .iter()
        .map(|&(path, text)| {
            (
                path,
                if path == "web/config/routes.rb" {
                    routes
                } else {
                    text
                },
            )
        })
        .collect();
    files.extend_from_slice(more);
    read(&files)
}

const HOST_ROUTES: &str =
    "Rails.application.routes.draw do\n  get \"sign_in\", to: \"accounts/sessions#new\"\nend\n";

#[test]
fn a_route_of_the_host_finds_the_one_controller_in_an_engine_of_the_repository() {
    // D451: the one match of the index across the Apps of the repository.
    let facts = with(HOST_ROUTES, &[]);
    assert_eq!(
        points(part(
            &facts,
            "ruby-file:gems/accounts/app/controllers/accounts/sessions_controller.rb"
        )),
        ["GET /sessions/new @ 3", "GET /sign_in @ 3"]
    );
    assert!(entries(&facts, "routes whose controller is not on the map").is_empty());
    // Two engines with the controller: no item, the entry.
    let facts = with(
        HOST_ROUTES,
        &[
            (
                "gems/billing/billing.gemspec",
                "Gem::Specification.new do |s|\n  s.name = \"billing\"\nend\n",
            ),
            (
                "gems/billing/lib/billing/engine.rb",
                "module Billing\n  class Engine < ::Rails::Engine\n  end\nend\n",
            ),
            (
                "gems/billing/app/controllers/accounts/sessions_controller.rb",
                "module Accounts\n  class SessionsController < ActionController::Base\n    def new; end\n  end\nend\n",
            ),
        ],
    );
    assert_eq!(
        entries(&facts, "routes whose controller is not on the map"),
        ["web/config/routes.rb:2"]
    );
}
