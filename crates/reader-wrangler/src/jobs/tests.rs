//! The jobs of a Wrangler file (21c, "The tests").

use ikarita_model::{Facts, ReaderError};

use crate::tests::{line, read};

fn jobs(files: &[(&str, &str)]) -> Vec<String> {
    read(files)
        .expect("the files can be read")
        .parts
        .iter()
        .filter(|part| part.role == ikarita_model::Role::Job)
        .map(line)
        .collect()
}

fn uses(facts: &Facts) -> Vec<String> {
    facts
        .uses
        .iter()
        .map(|fact| {
            format!(
                "{} -> {:?} {} {:?} {}:{}",
                fact.from,
                fact.target,
                fact.fact,
                fact.name,
                fact.place.path,
                fact.place.line.unwrap_or(0)
            )
        })
        .collect()
}

const CRONS: &str = r#"name = "jobs"
main = "build/worker/shim.mjs"

[triggers]
crons = ["0 3 * * *", "*/15 * * * *"]

[env.inherits]
name = "jobs-inherits"

[env.own.triggers]
crons = ["0 4 * * *"]

[env.staging.triggers]
crons = []
"#;

#[test]
fn two_crons_and_three_environments_give_one_cron_trigger() {
    let facts = read(&[("w/wrangler.toml", CRONS)]).expect("the file can be read");
    let found: Vec<String> = facts.parts.iter().map(line).collect();
    assert_eq!(
        found,
        [
            "cron-trigger:jobs (jobs) w/wrangler.toml:5 | schedule: */15 * * * *, schedule: 0 3 * * *, environment: inherits, environment: own: 0 4 * * *, environment: staging: none, worker: jobs, wrangler-file: w/wrangler.toml | "
        ]
    );
    let runs: Vec<String> = facts
        .runs
        .iter()
        .map(|run| {
            format!(
                "{} {} {} {:?}",
                run.job, run.main, run.handler, run.place.line
            )
        })
        .collect();
    assert_eq!(
        runs,
        ["cron-trigger:jobs w/build/worker/shim.mjs scheduled Some(5)"]
    );
    assert!(
        facts.not_looked_for.is_empty(),
        "{:?}",
        facts.not_looked_for
    );
}

#[test]
fn only_an_environment_with_a_cron_runs_and_an_empty_list_gives_no_job() {
    let own = "main = \"src/a.ts\"\n[env.night]\nmain = \"src/night.ts\"\n[env.night.triggers]\ncrons = [\"0 1 * * *\"]\n";
    let facts = read(&[("wrangler.toml", own)]).expect("the file can be read");
    assert_eq!(
        facts.parts.iter().map(line).collect::<Vec<_>>(),
        [
            "cron-trigger:. (.) wrangler.toml:5 | environment: night: 0 1 * * *, wrangler-file: wrangler.toml | "
        ]
    );
    assert_eq!(facts.runs[0].main, "src/night.ts");
    let empty = "[triggers]\ncrons = []\n";
    assert_eq!(jobs(&[("wrangler.toml", empty)]), Vec::<String>::new());
}

#[test]
fn a_consumer_of_two_queues_gives_one_job_and_two_consumes() {
    let text = r#"{
  "name": "orders",
  "main": "src/index.ts",
  "queues": {
    "consumers": [{ "queue": "orders" }, { "queue": "refunds" }],
  },
  "env": { "staging": { "queues": { "consumers": [{ "queue": "orders-staging" }] } } },
}
"#;
    let facts = read(&[("a/wrangler.jsonc", text)]).expect("the file can be read");
    let found: Vec<String> = facts
        .parts
        .iter()
        .filter(|part| part.role == ikarita_model::Role::Job)
        .map(line)
        .collect();
    assert_eq!(
        found,
        [
            "queue-consumer:orders (orders) a/wrangler.jsonc:5 | queue: orders, queue: refunds, environment: staging: orders-staging, worker: orders, wrangler-file: a/wrangler.jsonc | "
        ]
    );
    assert_eq!(
        uses(&facts),
        [
            "queue-consumer:orders -> Part(StableName(\"queue:orders\")) consumes Some(\"orders\") a/wrangler.jsonc:5",
            "queue-consumer:orders -> Part(StableName(\"queue:orders-staging\")) consumes Some(\"orders-staging\") a/wrangler.jsonc:7",
            "queue-consumer:orders -> Part(StableName(\"queue:refunds\")) consumes Some(\"refunds\") a/wrangler.jsonc:5",
        ]
    );
    assert_eq!(facts.runs[0].handler, "queue");
    assert_eq!(facts.runs[0].main, "a/src/index.ts");
}

#[test]
fn two_files_with_one_label_get_the_qualifier_and_no_main_gives_no_runs() {
    let text = "[triggers]\ncrons = [\"0 3 * * *\"]\n";
    let named = "name = \"x\"\n[triggers]\ncrons = [\"0 3 * * *\"]\n";
    let found = jobs(&[("a/wrangler.toml", named), ("b/wrangler.toml", named)]);
    assert_eq!(
        found,
        [
            "cron-trigger:x@a (x) a/wrangler.toml:3 | schedule: 0 3 * * *, worker: x, wrangler-file: a/wrangler.toml | ",
            "cron-trigger:x@b (x) b/wrangler.toml:3 | schedule: 0 3 * * *, worker: x, wrangler-file: b/wrangler.toml | ",
        ]
    );
    let facts = read(&[("wrangler.toml", text)]).expect("the file can be read");
    assert!(facts.runs.is_empty());
}

#[test]
fn a_wrong_type_of_triggers_or_crons_stops_the_tool() {
    for (text, message, at) in [
        ("triggers = 1\n", "triggers must be a table", 1),
        (
            "[triggers]\ncrons = \"0 3 * * *\"\n",
            "triggers.crons must be a list of strings",
            2,
        ),
        (
            "[env.a.triggers]\ncrons = [1]\n",
            "env.a.triggers.crons must be a list of strings",
            2,
        ),
    ] {
        let error = read(&[("wrangler.toml", text)]).expect_err("a broken file");
        assert_eq!(
            error,
            ReaderError::BrokenManifest {
                path: "wrangler.toml".to_owned(),
                line: Some(at),
                message: message.to_owned(),
            },
            "{text}"
        );
    }
}
