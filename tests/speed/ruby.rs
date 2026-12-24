//! 27d, "Size and speed" (D318, as D387): a Rails app of 1 000 Ruby files
//! of about 5 KB (models, services and controllers in nested modules that
//! name each other) has its map in the time of the tests of D318. Since
//! release B (27e) each model has an association, each controller has its
//! `resources` in `config/routes.rb` and two views. Since release C each
//! service calls a web address, and `config/recurring.yml` has a task for
//! each tenth service. The goal (at most 1
//! second for the release build) is measured on the computer of the
//! measures of 19a.

use crate::count;
use crate::harness::TestRepo;

/// The path and the text of the file `n`: a class in `module Area<k>` that
/// names the class of the next file. A model also has an association; a
/// controller is `Item<n>Controller` in `item<n>_controller.rb`; a
/// service calls a web address with `Net::HTTP`.
fn ruby_file(n: usize, all: usize) -> (String, String) {
    let folder = ["models", "services", "controllers"][n % 3];
    let to = (n + 1) % all;
    let area = n % 20;
    let next = format!("Area{}::Item{to}", to % 20);
    let methods: String = (0..60)
        .map(|k| format!("    def step{k}(value)\n      value.to_s + \"a text {k}\"\n    end\n\n"))
        .collect();
    let (class, file, association) = match folder {
        "controllers" => (
            format!("Item{n}Controller"),
            format!("item{n}_controller"),
            String::new(),
        ),
        "models" => (
            format!("Item{n}"),
            format!("item{n}"),
            format!(
                "    belongs_to :item{n}, class_name: \"Area{}::Item{}\"\n",
                (n + 3) % all % 20,
                (n + 3) % all
            ),
        ),
        _ => (
            format!("Item{n}"),
            format!("item{n}"),
            format!(
                "    BASE = \"https://api.area{area}.dev\"\n    def fetch = Net::HTTP.get(URI(\"#{{BASE}}/items/{n}\"))\n"
            ),
        ),
    };
    let text = format!(
        "# frozen_string_literal: true\n\nmodule Area{area}\n  # The item {n} of the area.\n  class {class}\n{association}    def call = {next}.new\n\n{methods}  end\nend\n"
    );
    (format!("app/{folder}/area{area}/{file}.rb"), text)
}

/// The recurring tasks of release C: one for each tenth service.
fn recurring(all: usize) -> String {
    let mut text = String::from("production:\n");
    for n in (0..all).filter(|n| n % 30 == 1) {
        text.push_str(&format!(
            "  task_{n}:\n    class: Area{}::Item{n}\n    schedule: every day at 3am\n",
            n % 20
        ));
    }
    text
}

/// The routes of the controllers: one `resources` in the namespace of
/// each area.
fn routes(all: usize) -> String {
    let mut text = String::from("Rails.application.routes.draw do\n");
    for area in 0..20 {
        text.push_str(&format!("  namespace :area{area} do\n"));
        for n in (0..all).filter(|n| n % 3 == 2 && n % 20 == area) {
            text.push_str(&format!(
                "    resources :item{n} do\n      get :step1, on: :member\n    end\n"
            ));
        }
        text.push_str("  end\n");
    }
    text.push_str("end\n");
    text
}

pub fn write(repo: &TestRepo, all: usize) {
    repo.write(
        "Gemfile",
        "source \"https://rubygems.org\"\ngem \"rails\"\n",
    );
    repo.write(
        "config/application.rb",
        "module Large\n  class Application < Rails::Application\n  end\nend\n",
    );
    repo.write("config/routes.rb", &routes(all));
    repo.write("config/recurring.yml", &recurring(all));
    for n in 0..all {
        let (path, text) = ruby_file(n, all);
        repo.write(&path, &text);
        if n % 3 == 2 {
            for view in ["index", "show"] {
                repo.write(
                    &format!("app/views/area{}/item{n}/{view}.html.erb", n % 20),
                    "<h1>Item</h1>\n",
                );
            }
        }
    }
}

/// The map has each part and each fact.
pub fn check(map: &str, all: usize) {
    let controllers = (0..all).filter(|n| n % 3 == 2).count();
    assert_eq!(count(map, "\"kind\":\"ruby-file\""), all, "each Ruby file");
    // A controller has 8 routes of `resources` and one `get`.
    assert_eq!(count(map, "\"rails-route\""), controllers * 9, "each route");
    assert_eq!(count(map, "\"rails-view\""), controllers * 2, "each view");
    let jobs = (0..all).filter(|n| n % 30 == 1).count();
    assert_eq!(count(map, "\"recurring-task\""), jobs, "each task is a job");
    assert!(map.contains("web-address:area3.dev"), "a service calls it");
    // The model `n` names the model `n + 3`. The class that the last ones
    // name can be a controller, whose constant is `Item2Controller`.
    let models = (0..all).filter(|n| n % 3 == 0);
    let named = models.filter(|n| (n + 3) % all % 3 != 2).count();
    assert_eq!(count(map, "\"belongs_to :item"), named, "each association");
}
