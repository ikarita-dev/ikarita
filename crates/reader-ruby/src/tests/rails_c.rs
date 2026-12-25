//! The whole reader on the jobs and the addresses of a Rails app in
//! memory (27e, release C).

use ikarita_model::{FactKind, FactName, Facts, UsesTarget};

use super::{part, read};

const BASE: &[(&str, &str)] = &[
    (
        "Gemfile",
        "gem \"rails\"\ngem \"sidekiq-scheduler\"\ngem \"whenever\", require: false\ngem \"good_job\"\n",
    ),
    (
        "config/application.rb",
        "module Shop\n  class Application < Rails::Application\n  end\nend\n",
    ),
    (
        "app/jobs/cleanup_job.rb",
        "class CleanupJob < ApplicationJob\nend\n",
    ),
    (
        "app/jobs/billing/invoice_job.rb",
        "module Billing\n  class InvoiceJob < ApplicationJob\n  end\nend\n",
    ),
    ("app/jobs/report.rb", "class Report\nend\n"),
    (
        "config/recurring.yml",
        "# examples:\n#   periodic_cleanup:\n#     class: CleanSoftDeletedRecordsJob\n\ndevelopment:\n  cleanup:\n    class: CleanupJob\n    schedule: every day at 3am\n\nproduction:\n  cleanup:\n    class: CleanupJob\n    schedule: every day at 4am\n    args: [ 1000, { batch_size: 500 } ]\n  invoices:\n    class: Billing::InvoiceJob\n    schedule: every hour\n  clear_finished:\n    command: \"SolidQueue::Job.clear_finished_in_batches\"\n    schedule: every hour at minute 12\n  missing:\n    class: MissingJob\n    schedule: every minute\n",
    ),
    (
        "config/sidekiq.yml",
        ":concurrency: 5\n:queues:\n  - default\n:scheduler:\n  :schedule:\n    Report:\n      every: 1h\n    nightly:\n      cron: \"0 2 * * *\"\n      class: CleanupJob\n",
    ),
    (
        "config/schedule.rb",
        "every 1.day, at: \"4:30 am\" do\n  runner \"Report.run\"\n  rake \"shop:sweep\"\nend\n\nevery :hour do\n  command \"/usr/bin/true\"\nend\n\nevery interval do\n  runner \"Report.run\"\nend\n",
    ),
];

fn uses_of<'a>(facts: &'a Facts, from: &str) -> Vec<(String, FactKind, Option<&'a str>, u32)> {
    facts
        .uses
        .iter()
        .filter(|used| used.from.as_str() == from)
        .map(|used| {
            let UsesTarget::Part(to) = &used.target else {
                panic!("a shared name");
            };
            (
                to.as_str().to_owned(),
                used.fact,
                used.name.as_deref(),
                used.place.line.unwrap_or(0),
            )
        })
        .collect()
}

fn facts_of(facts: &Facts, name: &str) -> Vec<(FactName, String)> {
    part(facts, name)
        .facts
        .iter()
        .map(|fact| (fact.name, fact.value.clone()))
        .collect()
}

#[test]
fn each_task_of_recurring_yml_is_one_job_over_its_environments() {
    let facts = read(BASE);
    let cleanup = part(&facts, "recurring-task:cleanup");
    assert_eq!(cleanup.word, "recurring task");
    assert_eq!(cleanup.label, "cleanup");
    assert_eq!(cleanup.code.line, Some(6));
    assert_eq!(
        facts_of(&facts, "recurring-task:cleanup"),
        [
            (FactName::LocalSchedule, "every day at 3am".to_owned()),
            (FactName::LocalSchedule, "every day at 4am".to_owned()),
            (FactName::Class, "CleanupJob".to_owned()),
            (FactName::Environment, "development".to_owned()),
            (FactName::Environment, "production".to_owned()),
            (FactName::ScheduleFile, "config/recurring.yml".to_owned()),
        ]
    );
    assert_eq!(
        uses_of(&facts, "recurring-task:cleanup"),
        [(
            "ruby-file:app/jobs/cleanup_job.rb".to_owned(),
            FactKind::Runs,
            Some("CleanupJob"),
            6
        )]
    );
    assert_eq!(
        uses_of(&facts, "recurring-task:invoices"),
        [(
            "ruby-file:app/jobs/billing/invoice_job.rb".to_owned(),
            FactKind::Runs,
            Some("Billing::InvoiceJob"),
            15
        )]
    );
    // A command runs in the App.
    assert_eq!(
        uses_of(&facts, "recurring-task:clear_finished"),
        [(
            "ruby-app:.".to_owned(),
            FactKind::Runs,
            Some("SolidQueue::Job.clear_finished_in_batches"),
            18
        )]
    );
    // A class with no file on the map: no line, the entry of 21c.
    assert!(uses_of(&facts, "recurring-task:missing").is_empty());
    assert!(
        facts
            .not_looked_for
            .iter()
            .any(|e| e.text == "jobs whose code is not on the map"
                && e.place.as_ref().and_then(|p| p.line) == Some(21))
    );
}

#[test]
fn the_schedule_of_sidekiq_scheduler_and_the_blocks_of_whenever() {
    let facts = read(BASE);
    let report = part(&facts, "sidekiq-cron:Report");
    assert_eq!(report.word, "Sidekiq cron job");
    assert_eq!(
        facts_of(&facts, "sidekiq-cron:Report"),
        [
            (FactName::LocalSchedule, "1h".to_owned()),
            (FactName::Class, "Report".to_owned()),
            (FactName::ScheduleFile, "config/sidekiq.yml".to_owned()),
        ]
    );
    assert_eq!(
        uses_of(&facts, "sidekiq-cron:nightly")[0].0,
        "ruby-file:app/jobs/cleanup_job.rb"
    );
    let day = "whenever-job:1.day, at: \"4:30 am\"";
    assert_eq!(part(&facts, day).label, "1.day, at: \"4:30 am\"");
    assert_eq!(
        facts_of(&facts, day),
        [
            (FactName::LocalSchedule, "1.day, at: \"4:30 am\"".to_owned()),
            (FactName::Command, "rake \"shop:sweep\"".to_owned()),
            (FactName::Command, "runner \"Report.run\"".to_owned()),
            (FactName::ScheduleFile, "config/schedule.rb".to_owned()),
        ]
    );
    assert_eq!(
        uses_of(&facts, day),
        [(
            "ruby-app:.".to_owned(),
            FactKind::Runs,
            Some("runner \"Report.run\""),
            1
        )]
    );
    assert!(
        facts
            .parts
            .iter()
            .any(|p| p.name.as_str() == "whenever-job::hour")
    );
    // `every interval`: a time in code; good_job: schedules in code.
    let in_code: Vec<(String, Option<u32>)> = facts
        .not_looked_for
        .iter()
        .filter(|e| e.text == "job schedules in code")
        .map(|e| {
            let place = e.place.as_ref().expect("a place");
            (place.path.clone(), place.line)
        })
        .collect();
    assert_eq!(
        in_code,
        [
            ("Gemfile".to_owned(), Some(4)),
            ("config/schedule.rb".to_owned(), Some(10))
        ]
    );
}

#[test]
fn a_file_that_cannot_be_read_and_a_gem_that_is_not_named() {
    let mut files: Vec<(&str, &str)> = BASE
        .iter()
        .filter(|(path, _)| *path != "config/recurring.yml" && *path != "Gemfile")
        .copied()
        .collect();
    files.push(("Gemfile", "gem \"rails\"\n"));
    files.push((
        "config/recurring.yml",
        "default: &default\n  a:\n    class: CleanupJob\nproduction:\n  <<: *default\n",
    ));
    let facts = read(&files);
    let known = ["ruby-app", "ruby-folder", "ruby-file", "config-folder"];
    assert!(facts.parts.iter().all(|p| known.contains(&p.kind.as_str())));
    assert!(
        facts
            .not_looked_for
            .iter()
            .any(|e| e.text == "job files that cannot be read"
                && e.place.as_ref().map(|p| p.path.as_str()) == Some("config/recurring.yml"))
    );
}

#[test]
fn two_apps_with_one_task_key_get_a_qualifier() {
    let app = |folder: &str| {
        [
            (format!("{folder}/Gemfile"), "gem \"rails\"\n".to_owned()),
            (
                format!("{folder}/config/application.rb"),
                "module A\n  class Application < Rails::Application\n  end\nend\n".to_owned(),
            ),
            (
                format!("{folder}/app/models/a.rb"),
                "class A\nend\n".to_owned(),
            ),
            (
                format!("{folder}/config/recurring.yml"),
                "production:\n  clear:\n    command: \"A.clear\"\n    schedule: every hour\n"
                    .to_owned(),
            ),
        ]
    };
    let owned: Vec<(String, String)> = app("one").into_iter().chain(app("two")).collect();
    let files: Vec<(&str, &str)> = owned
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let facts = read(&files);
    part(&facts, "recurring-task:clear@one");
    part(&facts, "recurring-task:clear@two");
}

#[test]
fn the_addresses_of_a_file_and_of_an_initializer() {
    let mut files: Vec<(&str, &str)> = BASE.to_vec();
    files.push((
        "app/services/weather.rb",
        "class Weather\n  BASE = \"https://api.skyfacts.dev\"\n  def today = Net::HTTP.get(URI(\"#{BASE}/today\"))\n  def other = Net::HTTP.get(URI(\"#{BASE}/other\"))\n  def link = \"https://#{zone}.skyfacts.dev\"\nend\n",
    ));
    files.push((
        "config/initializers/hooks.rb",
        "HOOKS = Faraday.new(url: \"https://hooks.pondly.dev\")\n",
    ));
    let facts = read(&files);
    let list: Vec<(&str, &str, bool, Option<u32>)> = facts
        .addresses
        .iter()
        .map(|a| (a.from.as_str(), a.host.as_str(), a.request, a.place.line))
        .collect();
    assert_eq!(
        list,
        [
            ("config-folder:config", "hooks.pondly.dev", true, Some(1)),
            (
                "ruby-file:app/services/weather.rb",
                "api.skyfacts.dev",
                true,
                Some(2)
            ),
        ]
    );
    assert!(
        facts
            .not_looked_for
            .iter()
            .any(|e| e.text == "addresses whose host is not a fixed text"
                && e.place.as_ref().and_then(|p| p.line) == Some(5))
    );
}
