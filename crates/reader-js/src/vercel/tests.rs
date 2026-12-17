//! The read of the crons of a `vercel.json` (21c).

use super::crons;

#[test]
fn each_item_with_a_path_and_a_schedule_counts() {
    let text = r#"{
  "crons": [
    { "path": "/api/cron/daily", "schedule": "0 5 * * *" },
    { "path": "/api/cron/daily", "schedule": "0 17 * * *" },
    { "path": "/api/cron/none" },
    3
  ]
}"#;
    let found: Vec<(String, String, u32)> = crons(text.as_bytes())
        .expect("a file that can be read")
        .into_iter()
        .map(|cron| (cron.path, cron.schedule, cron.line))
        .collect();
    assert_eq!(
        found,
        [
            ("/api/cron/daily".to_owned(), "0 5 * * *".to_owned(), 3),
            ("/api/cron/daily".to_owned(), "0 17 * * *".to_owned(), 4),
        ]
    );
    assert_eq!(crons(b"{}"), Some(Vec::new()));
}

#[test]
fn a_file_that_cannot_be_read_or_crons_of_another_type_gives_none() {
    for text in ["{ crons", r#"{ "crons": {} }"#, "[]"] {
        assert_eq!(crons(text.as_bytes()), None, "{text}");
    }
}
