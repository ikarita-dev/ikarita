//! The whole reader on small repositories in memory.

use ikarita_model::{Fact, FactName, Facts, LeftOutReason, UsesTarget};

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
    assert_eq!((app.label.as_str(), app.word.as_str()), (".", "Rails app"));
    assert_eq!(
        app.facts,
        [Fact {
            name: FactName::Module,
            value: "Shop".to_owned()
        }]
    );
    assert_eq!(facts.hosts, std::slice::from_ref(&app.name));
    let views = facts
        .folder_words
        .iter()
        .find(|known| known.folder == "app/views");
    assert_eq!(views.map(|known| known.word.as_str()), Some("Rails views"));
    assert_eq!(facts.folder_words.len(), 10);
    assert_eq!(app.tags, ["rails"]);
    assert_eq!(
        app.doc_comment.as_ref().map(|t| t.text.as_str()),
        Some("The shop: orders, payments and receipts.")
    );
    assert_eq!(app.code.path, "config/application.rb");
    // The files of `config/` belong to the part of that folder (33f).
    assert!(
        part(&facts, "config-folder:config")
            .own_files
            .contains(&"config/initializers/stripe.rb".to_owned())
    );
    assert_eq!(
        app.left_out,
        [
            (LeftOutReason::Tests, 1),
            (LeftOutReason::Scripts, 2),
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
    assert_eq!(facts.parts.len(), 1 + 1 + 7 + 8, "{names:?}");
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
            "orders_controller.rb -> order.rb (constant)",
            "orders_controller.rb -> refund.rb (constant)",
            "order.rb -> priceable.rb (constant)",
            // `belongs_to :customer` (27e, D417).
            "order.rb -> customer.rb (constant)",
            "order.rb -> tax_table.rb (constant)",
            "refund.rb -> order.rb (constant)",
        ]
    );
    // No line to the base classes of the app; the card says them (D424).
    assert_eq!(
        part(&facts, "ruby-file:app/models/order.rb").facts,
        [Fact {
            name: FactName::BaseClass,
            value: "ApplicationRecord".to_owned()
        }]
    );
    assert!(
        part(&facts, "ruby-file:app/models/application_record.rb")
            .facts
            .is_empty()
    );
    // The words of the known folders of Rails (D425).
    let word = |name: &str| part(&facts, name).word.clone();
    assert_eq!(word("ruby-folder:app/models"), "Rails models");
    assert_eq!(word("ruby-folder:app/models/concerns"), "Rails concerns");
    assert_eq!(word("ruby-folder:app/controllers"), "Rails controllers");
    assert_eq!(word("ruby-folder:app"), "folder");
    assert_eq!(word("ruby-folder:app/services"), "folder");
    assert_eq!(word("ruby-folder:lib"), "folder");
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

mod addresses;
mod apps;
mod rails_b;
mod rails_c;
mod request;
mod services;
