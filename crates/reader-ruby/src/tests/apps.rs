//! The whole reader on an engine, a Sinatra app and a Rack app in memory.

use ikarita_model::{Fact, FactKind, FactName, LeftOutReason};

use super::{part, read, relations};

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
            "gems/accounts/app/controllers/accounts/application_controller.rb",
            "module Accounts\n  class ApplicationController < ActionController::Base\n  end\nend\n",
        ),
        (
            "gems/accounts/app/controllers/accounts/links_controller.rb",
            "module Accounts\n  class LinksController < ApplicationController\n    def x = MagicLink.new\n  end\nend\n",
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
    assert!(found.contains(&"links_controller.rb -> magic_link.rb (constant)".to_owned()));
    assert!(
        !found.contains(&"links_controller.rb -> application_controller.rb (constant)".to_owned())
    );
    assert_eq!(
        part(
            &facts,
            "ruby-file:gems/accounts/app/controllers/accounts/links_controller.rb"
        )
        .facts,
        [Fact {
            name: FactName::BaseClass,
            value: "ApplicationController".to_owned()
        }]
    );
    assert_eq!(part(&facts, "ruby-app:app-host").label, "app-host");
    assert_eq!(part(&facts, "ruby-app:gems/accounts").label, "accounts");
    assert_eq!(facts.hosts.len(), 2);
    assert_eq!(
        part(&facts, "ruby-folder:gems/accounts/app/controllers").word,
        "Rails controllers"
    );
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

#[test]
fn a_rack_app_at_the_root_has_the_label_of_the_root_folder() {
    // The page shows the name of the repository for the label `.` (D427).
    let facts = read(&[
        ("config.ru", "require_relative \"app\"\nrun PriceApi\n"),
        ("app.rb", "class PriceApi < Sinatra::Base\nend\n"),
        ("Gemfile", "gem \"sinatra\"\n"),
    ]);
    let app = part(&facts, "ruby-app:.");
    assert_eq!(
        (app.label.as_str(), app.word.as_str()),
        (".", "Sinatra app")
    );
    assert!(facts.hosts.is_empty());
}
