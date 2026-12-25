//! The gems of the catalog, Active Record and the variables (27c, "Gems
//! as services and databases", "Variables").

use ikarita_model::{Facts, NotLookedFor, Place};

use super::read;

const APP: &[(&str, &str)] = &[
    (
        "Gemfile",
        "gem \"rails\"\ngem \"pg\", \"~> 1.5\"\ngem \"stripe\"\ngem \"sidekiq\"\ngem \"aws-sdk-s3\", require: false\ngem \"omniauth-google-oauth2\"\ngroup :test do\n  gem \"mongo\"\nend\n",
    ),
    (
        "config/application.rb",
        "module Shop\n  class Application < Rails::Application\n  end\nend\n",
    ),
    (
        "config/database.yml",
        "default: &default\n  adapter: postgresql\n  url: <%= ENV[\"DATABASE_URL\"] %>\ntest:\n  adapter: <%= ENV[\"ADAPTER\"] %>\nlocal:\n  adapter: sqlite3\n",
    ),
    (
        "config/initializers/stripe.rb",
        "Stripe.api_key = ENV.fetch(\"STRIPE_SECRET_KEY\")\n",
    ),
    (
        "app/models/application_record.rb",
        "class ApplicationRecord < ActiveRecord::Base\nend\n",
    ),
    (
        "app/services/upload.rb",
        "require \"aws-sdk-s3\"\nclass Upload\n  def call = Aws::S3::Client.new(region: ENV[\"AWS_REGION\"])\n  def other = ENV[name]\n  def test = Mongo::Client.new\nend\n",
    ),
    (
        "app/services/stripe/helper.rb",
        "module Stripe\n  class Helper\n  end\nend\n",
    ),
    (
        "app/services/only_helper.rb",
        "class OnlyHelper\n  def call = Stripe::Helper.new\nend\n",
    ),
    (
        "app/services/stripe_sync.rb",
        "# The own class of the app, with the name of a gem.\nclass StripeSync\n  def call = Stripe::Customer.list\nend\n",
    ),
];

/// Each package fact as `from name declared [variants]`.
fn packages(facts: &Facts) -> Vec<String> {
    facts
        .packages
        .iter()
        .map(|fact| {
            format!(
                "{} {} {} {:?} {}",
                fact.from,
                fact.name,
                if fact.declared { "declared" } else { "used" },
                fact.variants,
                fact.place.line.unwrap_or(0)
            )
        })
        .collect()
}

#[test]
fn the_gems_of_the_catalog_are_declared_by_the_app_and_used_by_the_files() {
    let facts = read(APP);
    assert_eq!(
        packages(&facts),
        [
            "config-folder:config stripe used [] 1",
            "ruby-app:. aws-sdk-s3 declared [] 5",
            "ruby-app:. omniauth-google-oauth2 declared [] 6",
            "ruby-app:. pg declared [] 2",
            "ruby-app:. sidekiq declared [] 4",
            "ruby-app:. stripe declared [] 3",
            "ruby-file:app/models/application_record.rb activerecord used [\"postgresql\", \"sqlite3\"] 1",
            "ruby-file:app/services/stripe_sync.rb stripe used [] 3",
            "ruby-file:app/services/upload.rb aws-sdk-s3 used [] 1",
            "ruby-file:app/services/upload.rb mongo used [] 5",
        ]
    );
    let record = facts
        .packages
        .iter()
        .find(|fact| fact.name == "activerecord")
        .unwrap();
    // The file names two engines: no line is the one of the two.
    assert_eq!(record.schema, Some(Place::file("config/database.yml")));
    let pg = facts
        .packages
        .iter()
        .find(|fact| fact.name == "pg")
        .unwrap();
    assert_eq!(
        (pg.version.as_deref(), pg.manifest.as_str()),
        (Some("~> 1.5"), "Gemfile")
    );
}

#[test]
fn an_app_with_no_adapter_gives_no_variant() {
    let mut files = APP.to_vec();
    files.retain(|(path, _)| *path != "config/database.yml");
    let facts = read(&files);
    let record = facts
        .packages
        .iter()
        .find(|fact| fact.name == "activerecord")
        .unwrap();
    assert!(record.variants.is_empty());
    assert_eq!(record.schema, None);
    let entry = NotLookedFor {
        text: "database packages that do not name their engine".to_owned(),
        place: Some(Place::line("app/models/application_record.rb", 1)),
    };
    assert!(facts.not_looked_for.contains(&entry));
}

#[test]
fn each_read_of_env_with_a_fixed_name_is_a_variable() {
    let facts = read(APP);
    let variables: Vec<String> = facts
        .variables
        .iter()
        .map(|fact| format!("{} {}", fact.from, fact.name))
        .collect();
    assert_eq!(
        variables,
        [
            "config-folder:config STRIPE_SECRET_KEY",
            "ruby-file:app/services/upload.rb AWS_REGION",
        ]
    );
    let entry = NotLookedFor {
        text: "environment variables with a name that is not a fixed text".to_owned(),
        place: Some(Place::line("app/services/upload.rb", 4)),
    };
    assert!(facts.not_looked_for.contains(&entry));
}

/// The tags of a Rails app: its framework and the gems of its interface,
/// sign-in, admin, API and command line, as the tags of npm (D439); not
/// another web framework, the asset tools, the jobs or a database driver
/// that a database box shows.
#[test]
fn the_tags_of_a_rails_app_are_its_main_frameworks() {
    let facts = read(&[
        (
            "Gemfile",
            "gem \"rails\"\ngem \"sinatra\"\ngem \"propshaft\"\ngem \"importmap-rails\"\ngem \"solid_queue\"\ngem \"pg\"\ngem \"turbo-rails\"\ngem \"devise\"\n",
        ),
        (
            "config/application.rb",
            "module Shop\n  class Application < Rails::Application\n  end\nend\n",
        ),
        (
            "app/models/application_record.rb",
            "class ApplicationRecord < ActiveRecord::Base\nend\n",
        ),
    ]);
    let app = facts
        .parts
        .iter()
        .find(|part| part.name.as_str() == "ruby-app:.");
    assert_eq!(
        app.map(|app| app.tags.clone()),
        Some(vec![
            "devise".to_owned(),
            "rails".to_owned(),
            "turbo-rails".to_owned()
        ])
    );
}
