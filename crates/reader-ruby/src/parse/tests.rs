use super::{RbFile, RbParser, RequireKind};

fn code(source: &str) -> RbFile {
    RbParser::new().expect("parser").code(source)
}

/// Each reference as `name @ nesting`, in the order of the file.
fn references(file: &RbFile) -> Vec<String> {
    file.references
        .iter()
        .map(|r| {
            let nesting = &file.nestings[r.nesting as usize];
            if nesting.is_empty() {
                r.name.clone()
            } else {
                format!("{} @ {}", r.name, nesting.join(" < "))
            }
        })
        .collect()
}

#[test]
fn the_declarations_have_their_full_names_and_docs() {
    let file = code(
        "# frozen_string_literal: true\n\nmodule Billing\n  # Gives the money back.\n  class Refund < ApplicationService\n  end\nend\nclass ::Top; end\nclass Admin::Report < ::Rails::Application; end\n",
    );
    let decls: Vec<(&str, u32, bool)> = file
        .decls
        .iter()
        .map(|d| (d.name.as_str(), d.line, d.top))
        .collect();
    assert_eq!(
        decls,
        [
            ("Billing", 3, true),
            ("Billing::Refund", 5, false),
            ("Top", 8, true),
            ("Admin::Report", 9, true)
        ]
    );
    assert_eq!(
        file.decls[1].doc.as_ref().map(|d| d.text.as_str()),
        Some("Gives the money back.")
    );
    assert_eq!(file.decls[0].doc, None);
    assert_eq!(
        file.decls[3].superclass.as_deref(),
        Some("::Rails::Application")
    );
    assert!(!file.partial);
}

#[test]
fn the_references_have_their_nesting_and_no_name_of_a_declaration() {
    let file = code(
        "module Billing\n  class Refund < Base\n    include Priceable\n    LIMIT = 3\n    def call\n      Order.find(1)\n      ::Order.new\n      Billing::Receipt::Error\n      foo::Bar\n      \"Order\".constantize\n      Order.where(x: 1)\n    end\n  end\nend\nclass A::B\n  C\nend\n",
    );
    assert_eq!(
        references(&file),
        [
            "Base @ Billing",
            "Priceable @ Billing::Refund < Billing",
            "Order @ Billing::Refund < Billing",
            "::Order @ Billing::Refund < Billing",
            "Billing::Receipt::Error @ Billing::Refund < Billing",
            "C @ A::B",
        ]
    );
    assert_eq!(file.references[2].line, 6);
}

#[test]
fn the_requires_with_a_fixed_text_and_the_first_other_one() {
    let file = code(
        "require \"json\"\nrequire_relative \"csv/reader\"\nload \"tasks.rb\"\nautoload :Writer, \"tidy/writer\"\nrequire File.join(__dir__, \"x\")\nrequire \"a#{b}\"\nKernel.require \"no\"\n",
    );
    let requires: Vec<(RequireKind, &str, u32)> = file
        .requires
        .iter()
        .map(|r| (r.kind, r.name.as_str(), r.line))
        .collect();
    assert_eq!(
        requires,
        [
            (RequireKind::Require, "json", 1),
            (RequireKind::Relative, "csv/reader", 2),
            (RequireKind::Load, "tasks.rb", 3),
            (RequireKind::Require, "tidy/writer", 4),
        ]
    );
    assert_eq!(file.dynamic, Some(5));
}

#[test]
fn a_file_with_an_error_gives_the_facts_before_it() {
    let file =
        code("require \"json\"\nclass Order < Base\n  def x(\nend\nclass Later\n  Customer\nend\n");
    assert!(file.partial);
    assert_eq!(file.requires.len(), 1);
    assert!(file.decls.iter().all(|decl| decl.name != "Later"));
    assert!(!references(&file).iter().any(|r| r.starts_with("Customer")));
    let file = code("class Broken\n  Prices\n  def x(\nend\nclass Later\n  App\nend\n");
    assert!(file.partial);
    assert!(references(&file).iter().any(|r| r.starts_with("Prices")));
    assert!(!references(&file).iter().any(|r| r.starts_with("App")));
}

#[test]
fn autoload_lib_gives_its_ignored_names() {
    let file = code(
        "module Shop\n  class Application < Rails::Application\n    config.autoload_lib(ignore: %w[assets tasks])\n  end\nend\n",
    );
    assert_eq!(file.autoload_ignore, ["assets", "tasks"]);
    let file = code("config.autoload_lib(ignore: [\"x\"])\n");
    assert_eq!(file.autoload_ignore, ["x"]);
}

#[test]
fn the_file_comment_of_a_script() {
    let file = code("#!/usr/bin/env ruby\n# Backs up the database.\n\nputs 1\n");
    assert_eq!(
        file.doc.map(|doc| doc.text).as_deref(),
        Some("Backs up the database.")
    );
}

#[test]
fn over_the_limit_the_first_references_count() {
    let source: String = (0..super::REFERENCES + 5)
        .map(|at| format!("C{at}\n"))
        .collect();
    let file = code(&source);
    assert!(file.over);
    assert_eq!(file.references.len(), super::REFERENCES);
}

#[test]
fn a_gemfile_gives_its_literal_gems_and_groups() {
    let mut parser = RbParser::new().expect("parser");
    let file = parser.gemfile(
        "source \"https://rubygems.org\"\ngemspec\ngem \"rails\", \"~> 8.0\"\ngem \"aws-sdk-s3\", require: false\ngroup :development, :test do\n  gem \"debug\"\nend\ngem \"capybara\", group: :test\nplatforms :jruby do\n  gem \"jdbc\"\nend\ngem \"accounts\", path: \"../gems/accounts\"\ngem name\neval_gemfile \"x\"\n%w[a b].each { |n| gem n }\nif ENV[\"X\"]\n  gem \"iffy\"\nend\n",
    );
    let gems: Vec<(&str, Vec<&str>)> = file
        .gems
        .iter()
        .map(|g| {
            (
                g.name.as_str(),
                g.groups.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    assert_eq!(
        gems,
        [
            ("rails", vec![]),
            ("aws-sdk-s3", vec![]),
            ("debug", vec!["development", "test"]),
            ("capybara", vec!["test"]),
            ("jdbc", vec![]),
            ("accounts", vec![]),
            ("iffy", vec![]),
        ]
    );
    assert_eq!(file.gems[0].version.as_deref(), Some("~> 8.0"));
    assert_eq!(file.gems[5].path.as_deref(), Some("../gems/accounts"));
    assert!(file.gemspec);
    assert_eq!(file.in_code, [14, 15]);
    assert!(!file.partial);
}

#[test]
fn a_gemfile_with_an_error_gives_the_gems_before_it() {
    let mut parser = RbParser::new().expect("parser");
    let file = parser.gemfile("gem \"rails\"\ngem \"pg\"\ngem (\ngem \"late\"\n");
    assert!(file.partial);
    let names: Vec<&str> = file.gems.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, ["rails", "pg"]);
}

#[test]
fn a_gemspec_gives_its_literal_fields() {
    let mut parser = RbParser::new().expect("parser");
    let spec = parser.gemspec(
        "Gem::Specification.new do |spec|\n  spec.name = \"tidy-csv\"\n  spec.summary = \"Reads messy CSV files.\"\n  spec.description = DESCRIPTION\n  spec.bindir = \"exe\"\n  spec.executables = [\"tidy-csv\"]\n  spec.add_dependency \"thor\", \"~> 1.3\"\n  spec.add_development_dependency \"rspec\"\nend\n",
    );
    assert_eq!(spec.name.as_deref(), Some("tidy-csv"));
    assert_eq!(
        spec.summary.as_ref().map(|f| (f.text.as_str(), f.line)),
        Some(("Reads messy CSV files.", 3))
    );
    assert_eq!(spec.description, None);
    assert_eq!(spec.bindir.as_deref(), Some("exe"));
    assert_eq!(spec.executables, ["tidy-csv"]);
    let deps: Vec<&str> = spec.dependencies.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(deps, ["thor"]);
}

#[test]
fn each_read_of_env_with_a_fixed_name_is_a_variable() {
    let file = code(
        "key = ENV[\"STRIPE_SECRET_KEY\"]\nurl = ENV.fetch(\"REDIS_URL\", \"redis://localhost\")\nENV.fetch(\"A\") { \"b\" }\nok = ENV.key?(\"FEATURE_X\") || ENV.include?('FEATURE_Y')\nother = ENV[name]\nENV[\"SET\"] = \"1\"\nclient.fetch(\"NOT_ENV\")\n",
    );
    let reads: Vec<(Option<&str>, u32)> = file
        .env
        .iter()
        .map(|read| (read.name.as_deref(), read.line))
        .collect();
    assert_eq!(
        reads,
        [
            (Some("STRIPE_SECRET_KEY"), 1),
            (Some("REDIS_URL"), 2),
            (Some("A"), 3),
            (Some("FEATURE_X"), 4),
            (Some("FEATURE_Y"), 4),
            (None, 5),
        ]
    );
}

#[test]
fn a_local_address_has_its_port_and_the_variable_whose_default_it_is() {
    let file = code(
        "class Planner\n  ENDPOINT = \"http://127.0.0.1:4100\".freeze\n  def url = ENV.fetch(\"PLANNER_URL\", ENDPOINT)\n  def other = \"http://localhost:5000/health\"\n  def far = \"https://example.com:4100\"\n  def direct = ENV.fetch(\"DIRECT_URL\", \"http://localhost:6000\")\nend\n",
    );
    let locals: Vec<(u16, &str, Option<&str>, u32)> = file
        .locals
        .iter()
        .map(|local| {
            (
                local.port,
                local.address.as_str(),
                local.variable.as_deref(),
                local.line,
            )
        })
        .collect();
    assert_eq!(
        locals,
        [
            (4100, "http://127.0.0.1:4100", Some("PLANNER_URL"), 2),
            (5000, "http://localhost:5000/health", None, 4),
            (6000, "http://localhost:6000", Some("DIRECT_URL"), 6),
        ]
    );
}

#[test]
fn the_associations_and_the_defs_of_a_model() {
    let file = code(
        "module Shop\n  class Order < ApplicationRecord\n    belongs_to :customer\n    has_many :line_items, dependent: :destroy\n    has_one :invoice, class_name: \"Billing::Invoice\"\n    belongs_to :owner, polymorphic: true\n    has_many :tags, through: :taggings\n    has_many :notes, class_name: name\n    def total; end\n    def self.recent; end\n    def total; end\n  end\nend\n",
    );
    let found: Vec<(&str, &str, Option<&str>, bool, u32)> = file
        .associations
        .iter()
        .map(|a| {
            (
                a.macro_name.as_str(),
                a.name.as_str(),
                a.class_name.as_deref(),
                a.unknown,
                a.line,
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("belongs_to", "customer", None, false, 3),
            ("has_many", "line_items", None, false, 4),
            ("has_one", "invoice", Some("Billing::Invoice"), false, 5),
            ("belongs_to", "owner", None, true, 6),
            ("has_many", "tags", None, false, 7),
            ("has_many", "notes", None, true, 8),
        ]
    );
    let nesting = &file.nestings[file.associations[0].nesting as usize];
    assert_eq!(nesting, &["Shop::Order".to_owned(), "Shop".to_owned()]);
    let defs: Vec<(&str, u32)> = file
        .defs
        .iter()
        .map(|d| (d.name.as_str(), d.line))
        .collect();
    assert_eq!(defs, [("total", 9)]);
}
