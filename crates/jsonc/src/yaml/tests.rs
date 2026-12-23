use super::{Entry, Value, map, read, text};

fn keys(entries: &[Entry]) -> Vec<(&str, u32)> {
    entries.iter().map(|e| (e.key.as_str(), e.line)).collect()
}

#[test]
fn a_recurring_file_gives_its_keys_with_their_lines() {
    let source = "# examples:\n#   periodic_cleanup:\n\nproduction:\n  clear_jobs:\n    command: \"SolidQueue::Job.clear_finished_in_batches(sleep_between_batches: 0.3)\"\n    schedule: every hour at minute 12\n  # A comment between keys.\n  refresh:\n    class: RefreshJob # the job\n    queue: background\n    args: [ 1000, { batch_size: 500 } ]\n    schedule: 'every day at 3am'\n";
    let top = read(source).expect("readable");
    assert_eq!(keys(&top), [("production", 4)]);
    let production = map(&top, "production").expect("a mapping");
    assert_eq!(keys(production), [("clear_jobs", 5), ("refresh", 9)]);
    let clear = map(production, "clear_jobs").expect("a mapping");
    assert_eq!(
        text(clear, "command"),
        Some("SolidQueue::Job.clear_finished_in_batches(sleep_between_batches: 0.3)")
    );
    assert_eq!(text(clear, "schedule"), Some("every hour at minute 12"));
    let refresh = map(production, "refresh").expect("a mapping");
    assert_eq!(text(refresh, "class"), Some("RefreshJob"));
    assert_eq!(text(refresh, "schedule"), Some("every day at 3am"));
    assert_eq!(refresh[2].value, Value::Other);
}

#[test]
fn symbol_keys_and_sequences_of_sidekiq() {
    let source = ":concurrency: 5\n:queues:\n  - default\n  - mail\n:scheduler:\n  :schedule:\n    hello:\n      cron: '0 * * * * *'\n      class: HelloWorld\nlist:\n- a\n- b\nlast: x\n";
    let top = read(source).expect("readable");
    assert_eq!(
        keys(&top),
        [
            (":concurrency", 1),
            (":queues", 2),
            (":scheduler", 5),
            ("list", 10),
            ("last", 13)
        ]
    );
    let texts = |words: [&str; 2]| Value::List(words.map(str::to_owned).to_vec());
    assert_eq!(top[1].value, texts(["default", "mail"]));
    assert_eq!(top[3].value, texts(["a", "b"]));
    let schedule = map(map(&top, "scheduler").expect("map"), "schedule").expect("map");
    assert_eq!(
        text(map(schedule, "hello").expect("map"), "cron"),
        Some("0 * * * * *")
    );
}

#[test]
fn quoted_texts_and_block_texts() {
    let source = "\"a key\": 'it''s'\nb: \"say \\\"hi\\\"\"\nc: |\n  line one\n  line two\nd: e # f\ng: \"h # i\"\n";
    let top = read(source).expect("readable");
    assert_eq!(text(&top, "a key"), Some("it's"));
    assert_eq!(text(&top, "b"), Some("say \"hi\""));
    assert_eq!(top[2].value, Value::Other);
    assert_eq!(text(&top, "d"), Some("e"));
    assert_eq!(text(&top, "g"), Some("h # i"));
}

#[test]
fn the_forms_that_cannot_be_read() {
    for source in [
        "default: &default\n  a: b\n",
        "production:\n  <<: *default\n",
        "a: *other\n",
        "a: !ruby/symbol b\n",
        "production:\n  job:\n    schedule: <%= ENV[\"X\"] %>\n",
        "a: [ 1,\n  2 ]\n",
        "a: b\n---\nc: d\n",
        "a: b\n  c\n",
        "a:\n\tb: c\n",
        "a: \"open\n",
        "- a\n",
        "just text\n",
    ] {
        assert_eq!(read(source), None, "{source:?}");
    }
}

#[test]
fn an_empty_file_and_a_first_document_marker() {
    assert_eq!(read(""), Some(Vec::new()));
    assert_eq!(read("# only a comment\n"), Some(Vec::new()));
    let top = read("---\na: b\n").expect("readable");
    assert_eq!(keys(&top), [("a", 2)]);
}

#[test]
fn a_flow_form_on_one_line() {
    let source = "a:\n  path: '/x/{id}'\n  methods: [GET, 'HEAD']\n  controller: { path: ../src/, 'a b': [1, {c: d}] }\n  empty: []\n  bad: { x }\nb:\n  - c: d\n";
    let top = read(source).expect("readable");
    let a = map(&top, "a").expect("a mapping");
    assert_eq!(text(a, "path"), Some("/x/{id}"));
    let texts = |words: &[&str]| Value::List(words.iter().map(|w| (*w).to_owned()).collect());
    assert_eq!(a[1].value, texts(&["GET", "HEAD"]));
    let inner = map(a, "controller").expect("a mapping");
    assert_eq!(text(inner, "path"), Some("../src/"));
    assert_eq!(keys(inner), [("path", 4), ("a b", 4)]);
    assert_eq!(inner[1].value, Value::Other);
    assert_eq!(a[3].value, texts(&[]));
    assert_eq!(a[4].value, Value::Other);
    assert_eq!(top[1].value, Value::Other);
}
