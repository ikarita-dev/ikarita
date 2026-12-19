//! The whole reader on small repositories in memory.

use ikarita_model::{FactKind, Facts, LeftOutReason, UsesTarget};

use crate::child::RbFiles;

fn read(files: &[(&str, &str)]) -> Facts {
    let mut repo: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    repo.sort();
    let mut memory = RbFiles::in_memory(files);
    super::read_files(&repo, &mut memory).expect("facts")
}

/// Each relation as `from -> to (fact)`, with the stable names.
fn relations(facts: &Facts) -> Vec<String> {
    facts
        .uses
        .iter()
        .map(|used| {
            let UsesTarget::Part(to) = &used.target else {
                panic!("a shared name");
            };
            let short = |name: &str| name.rsplit(['/', ':']).next().unwrap_or(name).to_owned();
            format!(
                "{} -> {} ({})",
                short(used.from.as_str()),
                short(to.as_str()),
                used.fact
            )
        })
        .collect()
}

fn part<'a>(facts: &'a Facts, name: &str) -> &'a ikarita_model::PartFact {
    facts
        .parts
        .iter()
        .find(|part| part.name.as_str() == name)
        .unwrap_or_else(|| panic!("no part {name}"))
}

const SHOP: &[(&str, &str)] = &[
    (
        "Gemfile",
        "source \"https://rubygems.org\"\ngem \"rails\"\ngem \"pg\"\ngem \"stripe\"\ngroup :development, :test do\n  gem \"debug\"\nend\n",
    ),
    (
        "config/application.rb",
        "require_relative \"boot\"\n\n# The shop: orders, payments and receipts.\nmodule Shop\n  class Application < Rails::Application\n    config.autoload_lib(ignore: %w[assets tasks])\n  end\nend\n",
    ),
    (
        "config/initializers/stripe.rb",
        "Stripe.api_key = ENV.fetch(\"STRIPE_SECRET_KEY\")\n",
    ),
    (
        "config.ru",
        "require_relative \"config/environment\"\nrun Rails.application\n",
    ),
    (
        "app/models/application_record.rb",
        "class ApplicationRecord < ActiveRecord::Base\n  primary_abstract_class\nend\n",
    ),
    (
        "app/models/order.rb",
        "# frozen_string_literal: true\n\n# One purchase of a customer.\nclass Order < ApplicationRecord\n  include Priceable\n  belongs_to :customer\n  def tax = TaxTable.for(self)\nend\n",
    ),
    (
        "app/models/customer.rb",
        "class Customer < ApplicationRecord\nend\n",
    ),
    (
        "app/models/concerns/priceable.rb",
        "module Priceable\n  extend ActiveSupport::Concern\nend\n",
    ),
    (
        "app/controllers/orders_controller.rb",
        "class OrdersController < ApplicationController\n  def show\n    Order.find(1)\n    Billing::Refund.new\n  end\nend\n",
    ),
    (
        "app/controllers/application_controller.rb",
        "class ApplicationController < ActionController::Base\nend\n",
    ),
    (
        "app/services/billing/refund.rb",
        "module Billing\n  # Gives the money back through Stripe.\n  class Refund\n    def call = Order.find(1)\n  end\nend\n",
    ),
    (
        "lib/tax_table.rb",
        "require \"json\"\nclass TaxTable\nend\n",
    ),
    ("lib/tasks/orders.rake", ""),
    (
        "db/migrate/20260101000000_create_orders.rb",
        "class CreateOrders < ActiveRecord::Migration[8.0]\nend\n",
    ),
    (
        "db/schema.rb",
        "# This file is auto-generated from the current state of the database.\n",
    ),
    (
        "test/models/order_test.rb",
        "class OrderTest < ActiveSupport::TestCase\nend\n",
    ),
    ("HomebrewFormula/shop.rb", "class Shop < Formula\nend\n"),
];

#[test]
fn a_rails_app_gives_its_folders_files_and_constant_lines() {
    let facts = read(SHOP);
    let app = part(&facts, "ruby-app:.");
    assert_eq!(
        (app.label.as_str(), app.word.as_str()),
        ("shop", "Rails app")
    );
    assert_eq!(app.tags, ["pg", "rails"]);
    assert_eq!(
        app.doc_comment.as_ref().map(|t| t.text.as_str()),
        Some("The shop: orders, payments and receipts.")
    );
    assert_eq!(app.code.path, "config/application.rb");
    assert!(
        app.own_files
            .contains(&"config/initializers/stripe.rb".to_owned())
    );
    assert_eq!(
        app.left_out,
        [
            (LeftOutReason::Tests, 1),
            (LeftOutReason::Scripts, 2),
            (LeftOutReason::Configuration, 2),
            (LeftOutReason::Packaging, 1),
        ]
    );
    let names: Vec<&str> = facts.parts.iter().map(|p| p.name.as_str()).collect();
    for name in [
        "ruby-folder:app",
        "ruby-folder:app/models",
        "ruby-folder:app/models/concerns",
        "ruby-folder:app/services/billing",
        "ruby-folder:lib",
        "ruby-file:app/models/order.rb",
        "ruby-file:lib/tax_table.rb",
    ] {
        assert!(names.contains(&name), "{name} in {names:?}");
    }
    assert_eq!(facts.parts.len(), 1 + 7 + 8, "{names:?}");
    assert_eq!(
        part(&facts, "ruby-file:app/models/order.rb")
            .doc_comment
            .as_ref()
            .map(|t| (t.text.as_str(), t.place.line)),
        Some(("One purchase of a customer.", Some(3)))
    );
    assert_eq!(
        relations(&facts),
        [
            "orders_controller.rb -> application_controller.rb (constant)",
            "orders_controller.rb -> order.rb (constant)",
            "orders_controller.rb -> refund.rb (constant)",
            "customer.rb -> application_record.rb (constant)",
            "order.rb -> application_record.rb (constant)",
            "order.rb -> priceable.rb (constant)",
            "order.rb -> tax_table.rb (constant)",
            "refund.rb -> order.rb (constant)",
        ]
    );
    let refund = facts
        .uses
        .iter()
        .find(|u| {
            u.from.as_str() == "ruby-file:app/controllers/orders_controller.rb"
                && matches!(&u.target, UsesTarget::Part(to) if to.as_str().ends_with("refund.rb"))
        })
        .expect("a line");
    assert_eq!(refund.name.as_deref(), Some("Billing::Refund"));
    assert_eq!(refund.place.line, Some(4));
    assert!(facts.not_owned.contains(&"db/schema.rb".to_owned()));
    assert!(
        facts
            .not_owned
            .contains(&"test/models/order_test.rb".to_owned())
    );
    assert!(
        !facts
            .not_owned
            .contains(&"config/initializers/stripe.rb".to_owned())
    );
}

#[test]
fn a_gem_with_a_command_gives_exact_require_lines() {
    let facts = read(&[
        (
            "tidy-csv.gemspec",
            "Gem::Specification.new do |spec|\n  spec.name = \"tidy-csv\"\n  spec.summary = \"Reads messy CSV files and writes clean ones.\"\n  spec.bindir = \"exe\"\n  spec.executables = [\"tidy-csv\"]\n  spec.add_dependency \"thor\"\n  spec.add_development_dependency \"rspec\"\nend\n",
        ),
        ("Gemfile", "source \"https://rubygems.org\"\ngemspec\n"),
        (
            "lib/tidy/csv.rb",
            "# frozen_string_literal: true\n\nrequire_relative \"csv/reader\"\nrequire_relative \"csv/version\"\n\nmodule Tidy\n  # Cleans CSV files.\n  module Csv\n  end\nend\n",
        ),
        (
            "lib/tidy/csv/reader.rb",
            "module Tidy\n  module Csv\n    class Reader\n    end\n  end\nend\n",
        ),
        (
            "lib/tidy/csv/writer.rb",
            "module Tidy\n  module Csv\n    class Writer\n      def go = Reader.new\n    end\n  end\nend\n",
        ),
        (
            "lib/tidy/csv/version.rb",
            "module Tidy\n  module Csv\n    VERSION = \"1.0\"\n  end\nend\n",
        ),
        (
            "exe/tidy-csv",
            "#!/usr/bin/env ruby\nrequire \"tidy/csv\"\n",
        ),
        (
            "spec/reader_spec.rb",
            "RSpec.describe Tidy::Csv::Reader do\nend\n",
        ),
        ("bin/console", "require \"irb\"\n"),
    ]);
    let app = part(&facts, "ruby-app:.");
    assert_eq!(
        (app.label.as_str(), app.word.as_str()),
        ("tidy-csv", "command-line program")
    );
    assert_eq!(
        app.manifest_description.as_ref().map(|t| t.text.as_str()),
        Some("Reads messy CSV files and writes clean ones.")
    );
    assert_eq!(
        app.doc_comment.as_ref().map(|t| t.text.as_str()),
        Some("Cleans CSV files.")
    );
    assert_eq!(app.tags, ["thor"]);
    let found = relations(&facts);
    assert!(
        found.contains(&"csv.rb -> reader.rb (import)".to_owned()),
        "{found:?}"
    );
    assert!(found.contains(&"csv.rb -> version.rb (import)".to_owned()));
    assert!(found.contains(&"tidy-csv -> csv.rb (import)".to_owned()));
    assert!(found.contains(&"writer.rb -> reader.rb (constant)".to_owned()));
    assert!(
        facts
            .parts
            .iter()
            .any(|p| p.name.as_str() == "ruby-file:exe/tidy-csv")
    );
}

#[test]
fn a_host_app_reaches_its_engine_gem() {
    let facts = read(&[
        (
            "app-host/Gemfile",
            "gem \"rails\"\ngem \"accounts\", path: \"../gems/accounts\"\n",
        ),
        (
            "app-host/config/application.rb",
            "module Host\n  class Application < Rails::Application\n  end\nend\n",
        ),
        (
            "app-host/app/controllers/home_controller.rb",
            "class HomeController\n  def x = Accounts::MagicLink.new\nend\n",
        ),
        (
            "gems/accounts/accounts.gemspec",
            "Gem::Specification.new do |s|\n  s.name = \"accounts\"\nend\n",
        ),
        ("gems/accounts/lib/accounts.rb", "module Accounts\nend\n"),
        (
            "gems/accounts/lib/accounts/engine.rb",
            "module Accounts\n  class Engine < ::Rails::Engine\n  end\nend\n",
        ),
        (
            "gems/accounts/app/services/accounts/magic_link.rb",
            "module Accounts\n  class MagicLink\n  end\nend\n",
        ),
        (
            "gems/accounts/lib/generators/accounts/install/templates/initializer.rb",
            "x = 1\n",
        ),
    ]);
    assert_eq!(part(&facts, "ruby-app:gems/accounts").word, "Rails engine");
    assert_eq!(part(&facts, "ruby-app:app-host").word, "Rails app");
    let found = relations(&facts);
    assert!(
        found.contains(&"app-host -> accounts (package-dependency)".to_owned()),
        "{found:?}"
    );
    assert!(found.contains(&"home_controller.rb -> magic_link.rb (constant)".to_owned()));
    assert_eq!(
        part(&facts, "ruby-app:gems/accounts").left_out,
        [(LeftOutReason::Generated, 1)]
    );
    let dependency = facts
        .uses
        .iter()
        .find(|u| u.fact == FactKind::PackageDependency)
        .expect("one");
    assert_eq!(dependency.place.line, Some(2));
}

#[test]
fn a_sinatra_app_and_loose_files() {
    let facts = read(&[
        (
            "api/config.ru",
            "# The public API of the price list.\n\nrequire_relative \"app\"\nrun PriceApi\n",
        ),
        (
            "api/app.rb",
            "require \"prices\"\nclass PriceApi < Sinatra::Base\nend\n",
        ),
        ("api/lib/prices.rb", "module Prices\nend\n"),
        ("api/Gemfile", "gem \"sinatra\"\n"),
        ("scripts/release.rb", "puts 1\n"),
        ("tools/a/backup.rb", "puts 1\n"),
        ("tools/b.rb", "puts 1\n"),
        ("Formula/tool.rb", "class Tool < Formula\nend\n"),
        ("site/Gemfile", "gem \"jekyll\"\n"),
    ]);
    let app = part(&facts, "ruby-app:api");
    assert_eq!(app.word, "Sinatra app");
    assert_eq!(
        app.doc_comment.as_ref().map(|t| t.text.as_str()),
        Some("The public API of the price list.")
    );
    assert!(
        !facts
            .parts
            .iter()
            .any(|p| p.name.as_str() == "ruby-app:site")
    );
    assert_eq!(relations(&facts), ["app.rb -> prices.rb (import)"]);
    let loose: Vec<&str> = facts
        .not_looked_for
        .iter()
        .filter(|e| e.text == crate::entries::LOOSE)
        .filter_map(|e| e.place.as_ref().map(|p| p.path.as_str()))
        .collect();
    assert_eq!(loose, ["scripts/release.rb", "tools/a/backup.rb"]);
}
